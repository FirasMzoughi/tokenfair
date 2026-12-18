# tokenfair (Dart and Flutter)

A small client for a [Tokenfair](../../README.md) gateway: chat, streaming, speech to text, text to speech and images.

```yaml
# pubspec.yaml, until the package is on pub.dev
dependencies:
  tokenfair:
    git:
      url: https://github.com/FirasMzoughi/tokenfair.git
      path: sdk/dart
```

```dart
import 'package:tokenfair/tokenfair.dart';

final ai = Tokenfair(
  baseUrl: 'https://ai.example.com',
  key: 'tf_mk_...', // a mobile key: made for apps, refused on websites
  userToken: () => Supabase.instance.client.auth.currentSession?.accessToken,
);

try {
  final reply = await ai.chat('Hello!');
  await for (final piece in ai.chatStream('Write a poem')) {
    setState(() => text += piece);
  }
} on TokenfairException catch (e) {
  showSnackBar(e.message); // already in the user's language
}
```

Without login, give each install its own id so each phone gets its own daily share:

```dart
final prefs = await SharedPreferences.getInstance();
final id = prefs.getString('tokenfair_device') ?? Tokenfair.newDeviceId();
await prefs.setString('tokenfair_device', id);
final ai = Tokenfair(baseUrl: '...', key: 'tf_mk_...', deviceId: id);
```

## Speech and images

These need `[media]` turned on in the gateway.

```dart
final text = await ai.transcribe(await File(path).readAsBytes(), filename: 'note.m4a', language: 'ar');
final speech = await ai.speak('مرحبا بك');   // speech.bytes, WAV from Groq's free voices
final img = await ai.image('a red fox in the snow');
Image.memory(img.bytes);
```

After each call, `ai.remaining` holds the requests the user has left today, and `ai.provider` the provider that answered.

Errors are `TokenfairException` with `message`, `status`, `code` (such as `user_daily_limit`), `retryAfter` in seconds and `resetsAt`.

Run the tests with `dart test`.
