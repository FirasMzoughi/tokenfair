import 'dart:convert';

import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:test/test.dart';
import 'package:tokenfair/tokenfair.dart';

void main() {
  test('chat sends the key and device id', () async {
    late http.Request seen;
    final client = MockClient((req) async {
      seen = req;
      return http.Response(
        jsonEncode({
          'choices': [
            {'message': {'content': 'hi'}}
          ]
        }),
        200,
        headers: {'content-type': 'application/json', 'x-tokenfair-requests-remaining': '4'},
      );
    });
    final ai = Tokenfair(baseUrl: 'https://gw.test/', key: 'tf_mk_x', deviceId: 'dev-1', lang: 'ar', client: client);
    expect(await ai.chat('hello'), 'hi');
    expect(seen.url.toString(), 'https://gw.test/v1/chat/completions');
    expect(seen.headers['Authorization'], 'Bearer tf_mk_x');
    expect(seen.headers['X-Tokenfair-Device'], 'dev-1');
    expect(seen.headers['X-Tokenfair-Lang'], 'ar');
    expect(ai.remaining, 4);
  });

  test('limits become a TokenfairException', () async {
    final client = MockClient((_) async => http.Response(
          jsonEncode({
            'error': {'message': 'Used up', 'code': 'user_daily_limit', 'retry_after_seconds': 60}
          }),
          429,
        ));
    final ai = Tokenfair(baseUrl: 'https://gw.test', key: 'k', client: client);
    expect(
      () => ai.chat('x'),
      throwsA(isA<TokenfairException>()
          .having((e) => e.code, 'code', 'user_daily_limit')
          .having((e) => e.retryAfter, 'retryAfter', 60)
          .having((e) => e.isLimit, 'isLimit', true)),
    );
  });

  test('chatStream yields pieces', () async {
    final sse = ['hel', 'lo']
            .map((p) => 'data: ${jsonEncode({
                  'choices': [
                    {'delta': {'content': p}}
                  ]
                })}\n\n')
            .join() +
        'data: [DONE]\n\n';
    final client = MockClient((_) async => http.Response(sse, 200, headers: {'content-type': 'text/event-stream'}));
    final ai = Tokenfair(baseUrl: 'https://gw.test', key: 'k', client: client);
    expect(await ai.chatStream('x').toList(), ['hel', 'lo']);
  });

  test('image decodes base64', () async {
    final client = MockClient((_) async => http.Response(
          jsonEncode({
            'data': [
              {'b64_json': 'QUJD'}
            ]
          }),
          200,
        ));
    final ai = Tokenfair(baseUrl: 'https://gw.test', key: 'k', client: client);
    final img = await ai.image('a fox');
    expect(utf8.decode(img.bytes), 'ABC');
  });

  test('speak returns audio bytes', () async {
    late http.Request seen;
    final client = MockClient((req) async {
      seen = req;
      return http.Response.bytes([82, 73, 70, 70], 200, headers: {'content-type': 'audio/wav'});
    });
    final ai = Tokenfair(baseUrl: 'https://gw.test', key: 'k', client: client);
    final out = await ai.speak('hello', voice: 'troy');
    expect(out.contentType, 'audio/wav');
    expect(out.bytes.length, 4);
    expect(jsonDecode(seen.body), {'model': 'auto', 'input': 'hello', 'voice': 'troy'});
  });
}
