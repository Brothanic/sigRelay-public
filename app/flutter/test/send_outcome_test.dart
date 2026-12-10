import 'dart:async';
import 'dart:collection';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/main.dart';
import 'package:sigrelay_memory/network_session.dart';
import 'package:sigrelay_memory/session.dart';

const _draft = 'Synthetic draft';
const _ready = NativeReply(0, NativeEvent(5, 0, '', 73));

NativeReply _sendEvent(String id, int outcome, {int flags = 73}) =>
    NativeReply(0, NativeEvent(2, outcome, '', flags, 0, 0, id));

class _SendBridge implements Bridge {
  _SendBridge(this.firstId, {this.sendOutcome = 5, this.sendFlags = 73});

  final String firstId;
  final int sendOutcome, sendFlags;
  final drafts = <String, String>{};
  final retries = <String, Queue<FutureOr<NativeReply>>>{};
  final retryCalls = <String>[];
  int polls = 0;

  @override
  Future<NativeReply> call(String operation, [String text = '']) async {
    switch (operation) {
      case 'open':
      case 'close':
        return const NativeReply(0);
      case 'history':
        return _ready;
      case 'fetch':
        polls++;
        return _ready;
      case 'status':
        return const NativeReply(0, NativeEvent(1, 0, '', 72));
      case 'login':
        return const NativeReply(0, NativeEvent(1, 0, '', 73));
      case 'send':
        drafts[firstId] = text;
        return _sendEvent(firstId, sendOutcome, flags: sendFlags);
      case 'pending':
        final index = int.parse(text);
        if (index >= drafts.length) {
          return NativeReply(0, NativeEvent(5, 0, '', 73, drafts.length));
        }
        final row = drafts.entries.elementAt(index);
        return NativeReply(
          0,
          NativeEvent(2, 1, row.value, 73, drafts.length, index + 1, row.key),
        );
      case 'retry':
        retryCalls.add(text);
        final reply = await retries[text]!.removeFirst();
        if (reply.event?.outcome == 2) drafts.remove(text);
        return reply;
      default:
        throw StateError('Unexpected operation: $operation');
    }
  }
}

void _expectDraft(Session session, String id) {
  expect(session.pendingSends, hasLength(1));
  final row = session.pendingSends.single;
  expect(row.id, id);
  expect(row.text, _draft);
  expect(session.canRetrySend, isTrue);
}

void main() {
  final first = 'ab' * 32;
  final second = 'cd' * 32;

  for (final outcome in [3, 4, 5]) {
    test(
      'attempt outcome $outcome keeps the draft across Close and Open',
      () async {
        final bridge = _SendBridge(first, sendOutcome: outcome)
          ..retries[first] = Queue.of([_sendEvent(first, 2)]);
        final session = NetworkSession(bridge);
        addTearDown(session.dispose);
        await session.run('open');
        await session.run('login');
        await session.run('send', _draft);
        _expectDraft(session, first);
        expect(session.unconfirmedSend, isFalse);
        if (outcome == 5) {
          expect(session.admission, contains('still pending'));
          expect(session.admission, contains('duplicate'));
          expect(session.manualSendStatus, contains('still pending'));
        }

        await session.run('close');
        await session.run('open');
        _expectDraft(session, first);
        expect(bridge.retryCalls, isEmpty);
        await session.run('login');
        expect(bridge.retryCalls, [first]);
        expect(session.pendingSends, isEmpty);
      },
    );
  }

  testWidgets('a foreground refusal does not start an automatic retry', (
    tester,
  ) async {
    final bridge = _SendBridge(first)
      ..retries[first] = Queue.of([_sendEvent(first, 2)]);
    final session = NetworkSession(bridge);
    try {
      await session.run('open');
      await session.run('login');
      await session.run('send', _draft);
      await tester.pump(Session.pollInterval);
      await tester.pump(Session.pollInterval);

      expect(bridge.retryCalls, isEmpty);
      expect(bridge.polls, 2);
      _expectDraft(session, first);
    } finally {
      session.dispose();
    }
  });

  testWidgets('a refused send remains visible through inactive and resume', (
    tester,
  ) async {
    final retry = Completer<NativeReply>();
    final bridge = _SendBridge(first)
      ..retries[first] = Queue.of([retry.future]);
    final session = NetworkSession(bridge);
    try {
      await session.run('open');
      await session.run('login');
      await session.run('send', _draft);
      _expectDraft(session, first);
      session.pausePolling();
      _expectDraft(session, first);
      await tester.pump(Session.pollInterval * 2);
      expect(bridge.retryCalls, isEmpty);

      session.resume();
      await tester.pump();
      expect(bridge.retryCalls, [first]);
      _expectDraft(session, first);
      retry.complete(_sendEvent(first, 2));
      await tester.pump();
      expect(session.pendingSends, isEmpty);
    } finally {
      session.dispose();
    }
  });

  testWidgets('a settled automatic retry resumes the pending queue', (
    tester,
  ) async {
    final bridge = _SendBridge(first)
      ..drafts.addAll({first: _draft, second: 'Second draft'})
      ..retries[first] = Queue.of([
        _sendEvent(first, 1, flags: 33 | 8),
        _sendEvent(first, 2),
      ])
      ..retries[second] = Queue.of([_sendEvent(second, 2)]);
    final session = NetworkSession(bridge);
    try {
      await session.run('open');
      await session.run('login');
      expect(bridge.retryCalls, [first]);

      await tester.pump(Session.pollInterval);
      expect(bridge.retryCalls, [first, first, second]);
      expect(session.pendingSends, isEmpty);
    } finally {
      session.dispose();
    }
  });

  testWidgets('an in-flight retry does not start the next while inactive', (
    tester,
  ) async {
    final retry = Completer<NativeReply>();
    final bridge = _SendBridge(first)
      ..drafts.addAll({first: _draft, second: 'Second draft'})
      ..retries[first] = Queue.of([retry.future])
      ..retries[second] = Queue.of([_sendEvent(second, 2)]);
    final session = NetworkSession(bridge);
    try {
      await session.run('open');
      final login = session.run('login');
      await tester.pump();
      expect(bridge.retryCalls, [first]);
      session.pausePolling();
      retry.complete(_sendEvent(first, 2));
      await login;
      expect(bridge.retryCalls, [first]);

      session.resume();
      await tester.pump();
      expect(bridge.retryCalls, [first, second]);
      expect(session.pendingSends, isEmpty);
    } finally {
      session.dispose();
    }
  });

  for (final (outcome, flags, caption, retryEnabled) in [
    (1, 72, 'Admission unknown. Sign in to retry.', false),
    (4, 73, 'Relay asked to try again later.', true),
    (3, 73, 'Stale attempt. A newer key release is needed.', false),
    (5, 73, 'Relay acceptance unconfirmed.', true),
  ]) {
    testWidgets('finished attempt $outcome has an actionable tile', (
      tester,
    ) async {
      final bridge = _SendBridge(first, sendOutcome: outcome, sendFlags: flags);
      final session = NetworkSession(bridge);
      await tester.binding.setSurfaceSize(const Size(1000, 1200));
      addTearDown(() => tester.binding.setSurfaceSize(null));
      await tester.pumpWidget(MemoryApp(session: session));
      await session.run('login');
      await session.run('send', _draft);
      await tester.pump();
      expect(find.text(caption), findsOneWidget);
      expect(find.text('Sending…'), findsNothing);
      final retry = find.widgetWithText(OutlinedButton, 'Retry same attempt');
      if (outcome == 3) {
        expect(retry, findsNothing);
      } else {
        expect(
          tester.widget<OutlinedButton>(retry).onPressed != null,
          retryEnabled,
        );
      }
      await tester.pumpWidget(const SizedBox.shrink());
    });
  }

  testWidgets('restored pending tile waits for login', (tester) async {
    final bridge = _SendBridge(first)..drafts[first] = _draft;
    final session = NetworkSession(bridge);
    await tester.binding.setSurfaceSize(const Size(1000, 1200));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    await tester.pumpWidget(MemoryApp(session: session));
    await session.run('open');
    await tester.pump();
    expect(find.text('Admission unknown. Sign in to retry.'), findsOneWidget);
    final retry = find.widgetWithText(OutlinedButton, 'Retry same attempt');
    expect(tester.widget<OutlinedButton>(retry).onPressed, isNull);
    expect(bridge.retryCalls, isEmpty);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('automatic exact retry survives storage full', (tester) async {
    final bridge = _SendBridge(
      first,
      sendOutcome: 1,
      sendFlags: 41,
    )..retries[first] = Queue.of([const NativeReply(13), _sendEvent(first, 2)]);
    final session = NetworkSession(bridge);
    try {
      await session.run('login');
      await session.run('send', _draft);
      await tester.pump(Session.pollInterval);
      expect(bridge.retryCalls, [first]);
      expect(session.unconfirmedSend, isTrue);
      expect(session.admission, contains('will retry the same message'));
      expect(session.failure, contains('sigRelay will keep trying'));
      await tester.pump(const Duration(seconds: 29));
      expect(bridge.retryCalls, [first]);
      await tester.pump(const Duration(seconds: 1));
      expect(bridge.retryCalls, [first, first]);
      expect(session.pendingSends, isEmpty);
      expect(session.unconfirmedSend, isFalse);
    } finally {
      session.dispose();
    }
  });

  test('an unconfirmed initial save can resolve as not sent', () async {
    final bridge = _SendBridge(first, sendOutcome: 1, sendFlags: 41)
      ..retries[first] = Queue.of([_sendEvent(first, 17)]);
    final session = NetworkSession(bridge);
    addTearDown(session.dispose);
    await session.run('login');
    await session.run('send', _draft);
    await session.retrySend(first);
    expect(session.admission, 'Not sent. The draft is still available.');
    expect(session.pendingSends, isEmpty);
  });

  test('storage full on retry still describes the draft as pending', () async {
    final bridge = _SendBridge(first, sendOutcome: 1)
      ..retries[first] = Queue.of([const NativeReply(13)]);
    final session = NetworkSession(bridge);
    addTearDown(session.dispose);
    await session.run('open');
    await session.run('login');
    await session.run('send', _draft);
    await session.retrySend(first);

    _expectDraft(session, first);
    expect(session.failure, isNot(contains('Not sent')));
    expect(session.failure, contains('still pending'));
  });
}
