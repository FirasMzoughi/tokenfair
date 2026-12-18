/// Client for a Tokenfair gateway.
///
/// ```dart
/// final ai = Tokenfair(
///   baseUrl: 'https://ai.example.com',
///   key: 'tf_mk_...',               // a mobile key
///   deviceId: savedInstallId,       // or userToken: () => supabase.auth.currentSession?.accessToken
/// );
/// final reply = await ai.chat('Hello!');
/// ```
library;

import 'dart:async';
import 'dart:convert';
import 'dart:math';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

/// A refusal from the gateway, such as a used-up daily share.
class TokenfairException implements Exception {
  TokenfairException(this.message, this.status, {this.code, this.retryAfter, this.resetsAt});

  /// A message ready to show to the user, in their language.
  final String message;

  /// HTTP status, or 0 when the gateway could not be reached.
  final int status;

  /// Tokenfair's code, such as `user_daily_limit` or `visitor_daily_limit`.
  final String? code;

  /// Seconds until the user can try again, when the limit says so.
  final int? retryAfter;

  /// When the daily share renews.
  final DateTime? resetsAt;

  /// True when the user has used today's share or is going too fast.
  bool get isLimit => status == 429;

  @override
  String toString() => 'TokenfairException($status, $code): $message';
}

/// One message of a conversation.
class ChatMessage {
  const ChatMessage(this.role, this.content);
  const ChatMessage.user(this.content) : role = 'user';
  const ChatMessage.assistant(this.content) : role = 'assistant';
  const ChatMessage.system(this.content) : role = 'system';

  final String role;
  final String content;

  Map<String, String> toJson() => {'role': role, 'content': content};
}

/// Spoken audio from [Tokenfair.speak].
class SpeechAudio {
  const SpeechAudio(this.bytes, this.contentType);
  final Uint8List bytes;
  final String contentType;
}

/// An image from [Tokenfair.image].
class GeneratedImage {
  const GeneratedImage(this.bytes, this.base64);
  final Uint8List bytes;
  final String base64;
}

typedef TokenGetter = FutureOr<String?> Function();

class Tokenfair {
  Tokenfair({
    required String baseUrl,
    required this.key,
    this.userToken,
    this.deviceId,
    this.user,
    this.lang,
    http.Client? client,
    this.timeout = const Duration(seconds: 90),
  })  : baseUrl = baseUrl.replaceAll(RegExp(r'/+$'), ''),
        _client = client ?? http.Client();

  /// Your gateway, such as `https://ai.example.com`.
  final String baseUrl;

  /// A Tokenfair key. Use a mobile key (`tf_mk_`) in a phone app.
  final String key;

  /// Returns the signed-in user's login token (Supabase or any JWT the gateway checks).
  TokenGetter? userToken;

  /// A stable id for this install, kept by the app. Used when there is no login.
  String? deviceId;

  /// The user's id. Only for server keys, on your own server.
  String? user;

  /// Language of Tokenfair's own messages, such as `ar`.
  String? lang;

  final Duration timeout;
  final http.Client _client;

  /// Requests left today for this user, from the last answer.
  int? remaining;

  /// Provider that answered the last request.
  String? provider;

  /// A random id to save once and pass as [deviceId].
  static String newDeviceId() {
    final r = Random.secure();
    return List.generate(16, (_) => r.nextInt(256).toRadixString(16).padLeft(2, '0')).join();
  }

  Future<Map<String, String>> _headers([Map<String, String> extra = const {}]) async {
    final h = <String, String>{'Authorization': 'Bearer $key', ...extra};
    final token = userToken == null ? null : await userToken!();
    if (token != null && token.isNotEmpty) h['X-User-Token'] = token;
    if (deviceId != null) h['X-Tokenfair-Device'] = deviceId!;
    if (user != null) h['X-Tokenfair-User'] = user!;
    if (lang != null) h['X-Tokenfair-Lang'] = lang!;
    return h;
  }

  Uri _uri(String path) => Uri.parse('$baseUrl$path');

  void _note(http.BaseResponse r) {
    remaining = int.tryParse(r.headers['x-tokenfair-requests-remaining'] ?? '');
    provider = r.headers['x-tokenfair-provider'];
  }

  TokenfairException _error(int status, String body) {
    try {
      final e = (jsonDecode(body) as Map<String, dynamic>)['error'] as Map<String, dynamic>;
      return TokenfairException(
        e['message'] as String? ?? 'AI request failed ($status)',
        status,
        code: e['code'] as String?,
        retryAfter: (e['retry_after_seconds'] as num?)?.toInt(),
        resetsAt: e['resets_at'] == null ? null : DateTime.tryParse(e['resets_at'] as String),
      );
    } catch (_) {
      return TokenfairException('AI request failed ($status)', status);
    }
  }

  Future<http.Response> _send(http.BaseRequest req) async {
    http.StreamedResponse s;
    try {
      s = await _client.send(req).timeout(timeout);
    } on TimeoutException {
      throw TokenfairException('The AI gateway took too long to answer.', 0);
    } catch (_) {
      throw TokenfairException('Cannot reach the AI gateway.', 0);
    }
    final r = await http.Response.fromStream(s);
    _note(r);
    if (r.statusCode >= 400) throw _error(r.statusCode, r.body);
    return r;
  }

  Future<http.Response> _postJson(String path, Map<String, dynamic> body) async {
    final req = http.Request('POST', _uri(path))
      ..headers.addAll(await _headers({'Content-Type': 'application/json'}))
      ..body = jsonEncode(body);
    return _send(req);
  }

  Map<String, dynamic> _chatBody(Object input, String model, int? maxTokens, bool stream) {
    final List<Map<String, String>> messages;
    if (input is String) {
      messages = [ChatMessage.user(input).toJson()];
    } else if (input is List<ChatMessage>) {
      messages = input.map((m) => m.toJson()).toList();
    } else {
      throw ArgumentError('input must be a String or a List<ChatMessage>');
    }
    return {
      'model': model,
      'messages': messages,
      'stream': stream,
      if (maxTokens != null) 'max_tokens': maxTokens,
    };
  }

  /// Ask for a reply. [input] is a `String` or a `List<ChatMessage>`.
  Future<String> chat(Object input, {String model = 'auto', int? maxTokens}) async {
    final r = await _postJson('/v1/chat/completions', _chatBody(input, model, maxTokens, false));
    final data = jsonDecode(utf8.decode(r.bodyBytes)) as Map<String, dynamic>;
    final choices = data['choices'] as List<dynamic>? ?? const [];
    if (choices.isEmpty) return '';
    return ((choices.first as Map<String, dynamic>)['message'] as Map<String, dynamic>?)?['content'] as String? ?? '';
  }

  /// The reply as it is written, piece by piece.
  Stream<String> chatStream(Object input, {String model = 'auto', int? maxTokens}) async* {
    final req = http.Request('POST', _uri('/v1/chat/completions'))
      ..headers.addAll(await _headers({'Content-Type': 'application/json'}))
      ..body = jsonEncode(_chatBody(input, model, maxTokens, true));
    http.StreamedResponse s;
    try {
      s = await _client.send(req).timeout(timeout);
    } on TimeoutException {
      throw TokenfairException('The AI gateway took too long to answer.', 0);
    } catch (_) {
      throw TokenfairException('Cannot reach the AI gateway.', 0);
    }
    _note(s);
    if (s.statusCode >= 400) {
      throw _error(s.statusCode, await s.stream.bytesToString());
    }
    await for (final line in s.stream.transform(utf8.decoder).transform(const LineSplitter())) {
      final l = line.trim();
      if (!l.startsWith('data:')) continue;
      final d = l.substring(5).trim();
      if (d == '[DONE]') continue;
      try {
        final j = jsonDecode(d) as Map<String, dynamic>;
        final choices = j['choices'] as List<dynamic>? ?? const [];
        if (choices.isEmpty) continue;
        final piece = ((choices.first as Map<String, dynamic>)['delta'] as Map<String, dynamic>?)?['content'];
        if (piece is String && piece.isNotEmpty) yield piece;
      } catch (_) {}
    }
  }

  /// Speech to text. [audio] is the recorded file, such as m4a, mp3, wav or ogg.
  Future<String> transcribe(
    List<int> audio, {
    String filename = 'audio.m4a',
    String? language,
    String? prompt,
    String model = 'auto',
  }) async {
    final req = http.MultipartRequest('POST', _uri('/v1/audio/transcriptions'))
      ..headers.addAll(await _headers())
      ..fields['model'] = model
      ..files.add(http.MultipartFile.fromBytes('file', audio, filename: filename));
    if (language != null) req.fields['language'] = language;
    if (prompt != null) req.fields['prompt'] = prompt;
    final r = await _send(req);
    final data = jsonDecode(utf8.decode(r.bodyBytes)) as Map<String, dynamic>;
    return data['text'] as String? ?? '';
  }

  /// Text to speech. Arabic text gets an Arabic voice when the gateway has one.
  Future<SpeechAudio> speak(String text, {String? voice, String model = 'auto'}) async {
    final r = await _postJson('/v1/audio/speech', {'model': model, 'input': text, if (voice != null) 'voice': voice});
    return SpeechAudio(r.bodyBytes, r.headers['content-type'] ?? 'audio/wav');
  }

  /// Make an image. Show it with `Image.memory(img.bytes)`.
  Future<GeneratedImage> image(String prompt, {int? seed, String model = 'auto'}) async {
    final r = await _postJson('/v1/images/generations', {'model': model, 'prompt': prompt, if (seed != null) 'seed': seed});
    final data = jsonDecode(utf8.decode(r.bodyBytes)) as Map<String, dynamic>;
    final items = data['data'] as List<dynamic>? ?? const [];
    final item = items.isEmpty ? const <String, dynamic>{} : items.first as Map<String, dynamic>;
    var b64 = item['b64_json'] as String? ?? '';
    final url = item['url'] as String? ?? '';
    if (b64.isEmpty && url.startsWith('data:')) b64 = url.substring(url.indexOf(',') + 1);
    return GeneratedImage(base64Decode(b64), b64);
  }

  /// Close the HTTP client when the app no longer needs it.
  void close() => _client.close();
}
