import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:sigrelay_memory/main.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/network_session.dart';
import 'package:sigrelay_memory/session.dart';

class LoginBridge implements Bridge {
  LoginBridge(this.reply);
  final NativeReply reply;
  @override
  Future<NativeReply> call(String operation, [String text = '']) async => reply;
}

class ThrowingLoginBridge implements Bridge {
  @override
  Future<NativeReply> call(String operation, [String text = '']) async {
    if (operation == 'login')
      throw const FormatException('synthetic bridge detail');
    return const NativeReply(0);
  }
}

void main() {
  testWidgets('longest Login stage stays visible on a narrow app surface', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    final s = NetworkSession(LoginBridge(const NativeReply(8, null, null, 10)));
    await tester.pumpWidget(MemoryApp(session: s));
    await s.run('login');
    await tester.pump();
    expect(find.text('Login failed: budget_expired'), findsOneWidget);
    expect(tester.takeException(), isNull);
    await tester.pumpWidget(const SizedBox());
  });

  test(
    'strict network record decoder accepts only closed diagnostic fields',
    () {
      final bytes = Uint8List(64);
      final d = ByteData.sublistView(bytes);
      d.setUint16(0, 2, Endian.little);
      d.setUint16(2, 8, Endian.little);
      d.setUint32(4, 5, Endian.little);
      d.setUint64(40, 4, Endian.little);
      d.setUint64(48, 8, Endian.little);
      d.setUint32(60, 8, Endian.little);
      expect(NativeBridge.decodeLoginDiagnostic(bytes).loginStage, 4);
      expect(() => NativeEvent.decode(bytes), throwsFormatException);
      for (final offset in [0, 2, 4, 8, 40, 47, 49, 56, 60]) {
        final bad = Uint8List.fromList(bytes)..[offset] = 255;
        expect(
          () => NativeBridge.decodeLoginDiagnostic(bad),
          throwsFormatException,
        );
      }
    },
  );

  test('all failed Login stages are visible and never authenticate', () async {
    const names = [
      'connect_tls',
      'challenge_exchange',
      'exporter',
      'challenge_validation',
      'proof_preparation',
      'proof_submission',
      'local_storage',
      'account_busy',
      'budget_clock',
      'budget_expired',
      'wrapper_error',
    ];
    for (var code = 1; code <= 11; code++) {
      final s = NetworkSession(LoginBridge(NativeReply(8, null, null, code)));
      await s.run('login');
      expect(s.failure, 'Login failed: ${names[code - 1]}');
      expect(s.connection, isNot(contains('/ authenticated')));
      s.dispose();
    }
    final skew = NetworkSession(
      LoginBridge(const NativeReply(8, null, null, 772)),
    );
    await skew.run('login');
    expect(skew.failure, 'Login failed: ffi_decode');
    skew.dispose();
  });

  test(
    'boundary failure is fixed and default session keeps its failure text',
    () async {
      final network = NetworkSession(
        LoginBridge(const NativeReply(7, null, null, null, true)),
      );
      await network.run('login');
      expect(network.failure, 'Login failed: ffi_decode');
      network.dispose();
      final reference = Session(LoginBridge(const NativeReply(7)));
      await reference.run('login');
      expect(reference.failure, 'Native operation unavailable.');
      reference.dispose();
    },
  );
  test('missing native stage preserves the closed boundary origin', () async {
    const cases = {
      5: 'no_native_host',
      6: 'account_busy',
      12: 'key_missing',
      4: 'native_panic_or_internal',
      7: 'wrapper_error',
      8: 'wrapper_error',
      9: 'wrapper_error',
    };
    for (final entry in cases.entries) {
      final s = NetworkSession(LoginBridge(NativeReply(entry.key)));
      await s.run('login');
      expect(s.failure, 'Login failed: ${entry.value}');
      s.dispose();
    }
    final s = NetworkSession(NativeBridge(loginDiagnostics: true));
    await s.run('login');
    expect(s.failure, 'Login failed: ffi_decode');
    s.dispose();
  });
  test(
    'thrown bridge errors use fixed ffi code without exception text',
    () async {
      final s = NetworkSession(ThrowingLoginBridge());
      await s.run('login');
      expect(s.failure, 'Login failed: ffi_decode');
      s.dispose();
    },
  );
}
