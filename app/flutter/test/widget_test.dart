import 'dart:typed_data';
import 'dart:async';
import 'package:flutter_test/flutter_test.dart';
import 'package:flutter/material.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/session.dart';
import 'package:sigrelay_memory/main.dart';

class FakeBridge implements Bridge {
  NativeReply reply = const NativeReply(5);
  int calls = 0;
  @override
  Future<NativeReply> call(String op, [String text = '']) async {
    calls++;
    if (op == 'next') return const NativeReply(0, NativeEvent(5, 0, '', 1));
    if (op == 'history')
      return const NativeReply(0, NativeEvent(5, 0, '', 64, 1));
    return reply;
  }
}

class DelayedBridge implements Bridge {
  final pending = Completer<NativeReply>();
  final operations = <String>[];
  @override
  Future<NativeReply> call(String operation, [String text = '']) {
    operations.add(operation);
    return operation == 'fetch'
        ? pending.future
        : Future.value(const NativeReply(0));
  }
}

void main() {
  test(
    'pause clears history and ignores an in-flight result before native close',
    () async {
      final bridge = DelayedBridge();
      final state = Session(bridge)..messages.add('synthetic cached text');
      final fetching = state.run('fetch');
      await state.suspend();
      bridge.pending.complete(
        const NativeReply(0, NativeEvent(3, 6, 'late synthetic text', 1, 1, 1)),
      );
      await fetching;
      expect(state.messages, isEmpty);
      expect(state.connection, 'Closed');
      expect(bridge.operations, ['fetch', 'close']);
      state.dispose();
    },
  );
  test(
    'missing key offers explicit reset and never creates automatically',
    () async {
      final bridge = FakeBridge()..reply = const NativeReply(12);
      final state = Session(bridge);
      await state.run('open');
      expect(state.failure.contains('explicit reset'), isTrue);
      expect(bridge.calls, 1);
      state.messages.add('synthetic cached text');
      await state.run('reset');
      expect(state.messages, isEmpty);
      expect(bridge.calls, 2);
      state.dispose();
    },
  );
  test('ABI event rejects bad version, lengths, kinds and malformed UTF8', () {
    for (final bytes in [Uint8List(63), Uint8List(16449), Uint8List(64)]) {
      expect(() => NativeEvent.decode(bytes), throwsFormatException);
    }
    final bytes = Uint8List(65);
    final d = ByteData.sublistView(bytes);
    d.setUint16(0, 2, Endian.little);
    d.setUint16(2, 3, Endian.little);
    d.setUint64(40, 1, Endian.little);
    d.setUint64(48, 1, Endian.little);
    d.setUint32(56, 1, Endian.little);
    bytes[64] = 255;
    expect(() => NativeEvent.decode(bytes), throwsFormatException);
    bytes[64] = 65;
    bytes[8] = 0xab;
    d.setUint32(60, 1 << 6, Endian.little);
    final message = NativeEvent.decode(bytes);
    expect(message.text, 'A');
    expect(message.id, 'ab${'00' * 31}');
    expect(message.settled, isTrue);
    d.setUint16(2, 2, Endian.little);
    d.setUint32(4, 1, Endian.little);
    expect(NativeEvent.decode(bytes).text, 'A');
    d.setUint32(60, 1 << 5, Endian.little);
    expect(NativeEvent.decode(bytes).settled, isFalse);
    expect(NativeEvent.decode(bytes).unconfirmedSend, isTrue);
    d.setUint16(2, 1, Endian.little);
    expect(() => NativeEvent.decode(bytes), throwsFormatException);
  });
  test(
    'unprovisioned or unavailable native host never fabricates a send',
    () async {
      final bridge = FakeBridge();
      final state = Session(bridge);
      await state.run('send', 'synthetic');
      expect(state.failure.isNotEmpty, isTrue);
      expect(state.messages.isEmpty, isTrue);
      expect(state.admission.isEmpty, isTrue);
      expect(state.busy, isFalse);
      state.dispose();
    },
  );
  test('only native message events populate memory history', () async {
    final bridge = FakeBridge()
      ..reply = const NativeReply(0, NativeEvent(2, 2, '', 1));
    final state = Session(bridge);
    await state.run('send', 'synthetic');
    expect(state.messages.isEmpty, isTrue);
    expect(state.admission.contains('peer delivery unknown'), isTrue);
    bridge.reply = const NativeReply(
      0,
      NativeEvent(3, 6, 'synthetic', 1, 1, 1),
    );
    await state.run('fetch');
    expect(state.messages.length, 1);
    expect(state.connection, 'Authenticated');
    bridge.reply = const NativeReply(0, NativeEvent(7, 0, '', 0, 4));
    await state.run('fetch');
    expect(state.connection, 'Not authenticated');
    expect(state.gap.contains('4 missed messages'), isTrue);
    expect(state.gap.contains('history may be incomplete'), isTrue);
    bridge.reply = const NativeReply(5);
    await state.run('fetch');
    expect(state.connection, 'Authentication unknown');
    state.dispose();
    expect(state.messages.isEmpty, isTrue);
  });
  test(
    'real bridge bounds input and returns unavailable without native library',
    () async {
      final bridge = NativeBridge();
      expect((await bridge.call('send', '')).status, 1);
      expect((await bridge.call('send', 'x' * 16385)).status, 1);
      expect((await bridge.call('wire')).status, 11);
      expect((await bridge.call('status')).status, 7);
    },
  );
  testWidgets('narrow compose, send failure and empty list remain readable', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    await tester.pumpWidget(MemoryApp(session: Session(FakeBridge())));
    expect(
      find.textContaining('Synthetic reference account only'),
      findsOneWidget,
    );
    await tester.tap(find.text('Send synthetic text'));
    await tester.pumpAndSettle();
    expect(
      find.text('No native host. Open or create a development account.'),
      findsOneWidget,
    );
    expect(find.text('Synthetic development message'), findsOneWidget);
    await tester.scrollUntilVisible(
      find.text('No received messages.'),
      150,
      scrollable: find.byType(Scrollable).first,
    );
    expect(find.text('No received messages.'), findsOneWidget);
    expect(tester.takeException(), isNull);
  });
}
