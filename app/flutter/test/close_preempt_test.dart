import 'dart:async';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/network_session.dart';
import 'package:sigrelay_memory/session.dart';
import 'support/poll_bridge.dart' show CloseBridge, PollBridge, idle;

void main() {
  for (final phase in ['fetch', 'drain']) {
    for (final failure in [false, true]) {
      testWidgets(
        'Close during $phase, fetch failure $failure, stops polling',
        (tester) async {
          final b = PollBridge()..next = Completer<NativeReply>();
          final s = NetworkSession(b);
          await s.run('login');
          final checking = s.run('fetch');
          if (phase == 'drain') {
            b.fetch.complete(
              const NativeReply(0, NativeEvent(3, 0, 'row', 9, 1, 1)),
            );
            await tester.pump();
          }
          await s.run('send', 'synthetic pending');
          await s.run('close');
          expect(
            s.manualSendStatus,
            contains('Closing after the current check'),
          );
          for (final op in ['send', 'login', 'reconnect', 'close']) {
            await s.run(op, 'synthetic extra');
            expect(
              s.manualSendStatus,
              contains('Closing after the current check'),
            );
          }
          s.resume();
          await tester.pump(const Duration(seconds: 1));
          expect(b.operations.where((op) => op == 'fetch').length, 1);
          expect(b.operations.contains('close'), isFalse);
          final result = failure ? const NativeReply(9) : idle;
          if (phase == 'drain') {
            b.next!.complete(result);
          } else {
            b.fetch.complete(result);
          }
          await checking;
          expect(b.operations.last, 'close');
          expect(b.operations.where((op) => op == 'close').length, 1);
          expect(b.sent, isEmpty);
          expect(b.maxActive, 1);
          expect(s.connection, 'Closed');
          await tester.pump(const Duration(seconds: 1));
          expect(b.operations.last, 'close');
          s.dispose();
        },
      );
    }
  }

  testWidgets('successful native Close has visible Closed state and no poll', (
    tester,
  ) async {
    final b = CloseBridge();
    final s = NetworkSession(b);
    await s.run('login');
    final checking = s.run('fetch');
    await s.run('close');
    b.fetch.complete(idle);
    await checking;
    expect(s.connection, 'Closed');
    expect(s.manualSendStatus, contains('Closed; polling stopped.'));
    expect(s.busy, isFalse);
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations, ['login', 'fetch', 'close']);
    s.dispose();
  });

  testWidgets('failed Close stops polling and reports uncertainty', (
    tester,
  ) async {
    final b = CloseBridge()..closing = Completer<NativeReply>();
    final s = NetworkSession(b);
    await s.run('login');
    final checking = s.run('fetch');
    await s.run('close');
    b.fetch.complete(idle);
    await tester.pump();
    b.closing!.complete(const NativeReply(9));
    await checking;
    expect(s.failure, 'Disconnected.');
    expect(s.manualSendStatus, contains('Close unavailable; polling stopped'));
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations, ['login', 'fetch', 'close']);
    s.dispose();
  });

  testWidgets('Close survives inactive but suspension clears the queue', (
    tester,
  ) async {
    for (final suspend in [false, true]) {
      final b = CloseBridge();
      final s = NetworkSession(b);
      await s.run('login');
      final checking = s.run('fetch');
      await s.run('close');
      if (suspend) {
        await s.suspend();
      } else {
        s.pausePolling();
      }
      b.fetch.complete(idle);
      await checking;
      s.resume();
      await tester.pump(const Duration(seconds: 1));
      expect(b.operations.where((op) => op == 'close').length, 1);
      expect(s.connection, 'Closed');
      s.dispose();
    }
  });

  testWidgets('Send during drain queues once and other taps preserve notice', (
    tester,
  ) async {
    final b = PollBridge()..next = Completer<NativeReply>();
    final s = NetworkSession(b);
    await s.run('login');
    final checking = s.run('fetch');
    b.fetch.complete(const NativeReply(0, NativeEvent(3, 0, 'row', 9, 1, 1)));
    await tester.pump();
    await s.run('send', 'synthetic');
    for (final op in [
      'login',
      'open',
      'reset',
      'fetch',
      'cancel',
      'reconnect',
    ]) {
      await s.run(op);
      expect(s.manualSendStatus, contains('Sending after the current check'));
    }
    b.next!.complete(idle);
    await tester.pump();
    expect(b.sent, ['synthetic']);
    b.send.complete(const NativeReply(0, NativeEvent(2, 2, '', 9)));
    await checking;
    expect(s.admittedManualSends, 1);
    expect(b.maxActive, 1);
    s.dispose();
  });

  testWidgets('resume during send never creates an unsolicited busy notice', (
    tester,
  ) async {
    final b = PollBridge();
    final s = NetworkSession(b);
    await s.run('login');
    final sending = s.run('send', 'synthetic');
    s.pausePolling();
    s.resume();
    await tester.pump(const Duration(seconds: 1));
    expect(b.operations, ['login', 'send']);
    expect(s.manualSendStatus, contains('Sending; awaiting admission'));
    b.send.complete(const NativeReply(0, NativeEvent(2, 2, '', 9)));
    await sending;
    s.dispose();
  });

  testWidgets('paused and suspending taps report refusal without queueing', (
    tester,
  ) async {
    final b = CloseBridge()..closing = Completer<NativeReply>();
    final s = NetworkSession(b);
    s.pausePolling();
    await s.run('send', 'synthetic');
    expect(s.manualSendStatus, contains('App paused or closing'));
    s.resume();
    final closing = s.suspend();
    s.resume();
    await s.run('login');
    expect(s.manualSendStatus, contains('App paused or closing'));
    expect(b.operations, ['close']);
    b.closing!.complete(const NativeReply(0));
    await closing;
    s.dispose();
  });

  testWidgets('default Session keeps busy Close refusal', (tester) async {
    final b = CloseBridge();
    final s = Session(b, network: true);
    await s.run('login');
    final checking = s.run('fetch');
    await s.run('close');
    b.fetch.complete(idle);
    await checking;
    expect(b.operations, ['login', 'fetch']);
    s.dispose();
  });
}
