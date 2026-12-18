import 'package:tokenfair/tokenfair.dart';

Future<void> main() async {
  final ai = Tokenfair(
    baseUrl: 'https://ai.example.com',
    key: 'tf_mk_your_mobile_key',
    deviceId: Tokenfair.newDeviceId(), // save this once per install, e.g. with shared_preferences
  );
  try {
    print(await ai.chat('Say hello in Arabic'));
    await for (final piece in ai.chatStream('Write a short poem')) {
      print(piece);
    }
  } on TokenfairException catch (e) {
    print(e.message); // ready to show, e.g. "You've used today's AI allowance..."
  } finally {
    ai.close();
  }
}
