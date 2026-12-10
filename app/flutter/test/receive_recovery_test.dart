import 'dart:collection';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sigrelay_memory/bridge.dart';
import 'package:sigrelay_memory/main.dart';
import 'package:sigrelay_memory/session.dart';

class ReceiveBridge implements Bridge {
  final replies = <String, Queue<NativeReply>>{};
  final calls = <String>[];

  void add(String command, List<NativeReply> values) {
    replies[command] = Queue.of(values);
  }

  @override
  Future<NativeReply> call(String operation, [String text = '']) async {
    final command = text.isEmpty ? operation : '$operation $text';
    calls.add(command);
    final queue = replies[command];
    return queue == null || queue.isEmpty
        ? const NativeReply(7)
        : queue.removeFirst();
  }
}

const first = NativeReply(
  0,
  NativeEvent(3, 6, 'First synthetic message', 65, 2, 1),
);
const second = NativeReply(
  0,
  NativeEvent(3, 6, 'Second synthetic message', 65, 2, 2),
);
const idle = NativeReply(0, NativeEvent(5, 0, '', 65, 2));

void main() {
  test('reference fetch drains all messages and can fetch again', () async {
    final bridge = ReceiveBridge()
      ..add('fetch', [first, idle])
      ..add('next', [second, idle]);
    final session = Session(bridge);
    await session.run('fetch');
    await session.run('fetch');
    expect(session.messages, hasLength(2));
    expect(bridge.calls, ['fetch', 'next', 'next', 'fetch']);
    session.dispose();
  });

  test('failed CURSOR recovers committed rows from history', () async {
    final bridge = ReceiveBridge()
      ..add('fetch', [const NativeReply(9)])
      ..add('history 0', [first])
      ..add('history 1', [second])
      ..add('history ${1 << 62}', [idle]);
    final session = Session(bridge, network: true);
    await session.run('fetch');
    expect(session.messages, hasLength(2));
    expect(session.failure, 'Disconnected.');
    session.dispose();
  });

  testWidgets('a blocked conversation stays visible and stops polling', (
    tester,
  ) async {
    final bridge = ReceiveBridge()
      ..add('fetch', [const NativeReply(0, NativeEvent(4, 5, '', 9))])
      ..add('next', [idle]);
    final session = Session(bridge, network: true);
    await tester.pumpWidget(MemoryApp(session: session));
    await session.run('fetch');
    await tester.pump();
    expect(
      find.textContaining('Receiving in this conversation is blocked'),
      findsOneWidget,
    );
    await tester.pump(const Duration(milliseconds: 400));
    expect(bridge.calls.where((command) => command == 'fetch'), hasLength(1));
    await tester.pumpWidget(const SizedBox.shrink());
  });

  test(
    'permanent key failure gives explicit recovery without a reset',
    () async {
      final bridge = ReceiveBridge()..add('open', [const NativeReply(16)]);
      final session = Session(bridge);
      await session.run('open');
      expect(session.failure, contains('explicit reset'));
      expect(bridge.calls, ['open']);
      session.dispose();
    },
  );
  test('uncertain account storage asks the user to open the account', () async {
    final bridge = ReceiveBridge()
      ..add('open', [const NativeReply(15)])
      ..add('create', [const NativeReply(15)]);
    final session = Session(bridge);
    await session.run('open');
    expect(session.failure, contains('Try opening the account again.'));
    await session.run('create');
    expect(session.failure, contains('Try opening the account.'));
    expect(bridge.calls, ['open', 'create']);
    session.dispose();
  });

  test('reopening finds the newest history past the first 256 rows', () async {
    final bridge = ReceiveBridge()
      ..add('open', [const NativeReply(0)])
      ..add('status', [idle])
      ..add('pending 0', [const NativeReply(0, NativeEvent(5, 0, '', 65))])
      ..add('history ${1 << 62}', [
        const NativeReply(0, NativeEvent(5, 0, '', 65, 300)),
      ]);
    for (var index = 44; index < 300; index++) {
      bridge.add('history $index', [
        NativeReply(
          0,
          NativeEvent(3, 6, 'Synthetic row $index', 1, 300, index + 1),
        ),
      ]);
    }
    final session = Session(bridge);
    await session.run('open');
    expect(session.messages, hasLength(256));
    expect(session.messages.first, 'Synthetic row 44');
    expect(session.messages.last, 'Synthetic row 299');
    session.dispose();
  });

  testWidgets('storage full retries at 30 seconds and on resume', (
    tester,
  ) async {
    const networkIdle = NativeReply(0, NativeEvent(5, 0, '', 73));
    final bridge = ReceiveBridge()
      ..add('login', [networkIdle])
      ..add('fetch', [
        const NativeReply(13),
        const NativeReply(13),
        networkIdle,
      ])
      ..add('history ${1 << 62}', [networkIdle, networkIdle]);
    final session = Session(bridge, network: true);
    await session.run('login');
    await tester.pump(Session.pollInterval);
    expect(session.failure, contains('Storage full'));
    await tester.pump(const Duration(seconds: 29));
    expect(bridge.calls.where((op) => op == 'fetch'), hasLength(1));
    await tester.pump(const Duration(seconds: 1));
    expect(bridge.calls.where((op) => op == 'fetch'), hasLength(2));
    session.pausePolling();
    session.resume();
    await tester.pump();
    expect(bridge.calls.where((op) => op == 'fetch'), hasLength(3));
    expect(session.failure, isEmpty);
    session.dispose();
  });

  _testPollingRecovery();

  test('unconfirmed send offers only exact retry', () async {
    final id = 'ab' * 32;
    final bridge = ReceiveBridge()
      ..add('send synthetic draft', [
        NativeReply(0, NativeEvent(2, 1, '', 33, 0, 0, id)),
      ])
      ..add('retry $id', [NativeReply(0, NativeEvent(2, 2, '', 65, 1, 1, id))]);
    final session = Session(bridge);
    await session.run('send', 'synthetic draft');
    expect(session.canRetrySend, isTrue);
    await session.run('send', 'synthetic draft');
    await session.retrySend();
    expect(bridge.calls, ['send synthetic draft', 'retry $id']);
    expect(session.canRetrySend, isFalse);
    session.dispose();
  });
  test(
    'history extent loads later rows and retries every unresolved read',
    () async {
      const third = NativeReply(
        0,
        NativeEvent(3, 6, 'Third synthetic message', 1, 3, 3),
      );
      const end = NativeReply(0, NativeEvent(5, 0, '', 65, 3));
      final bridge = ReceiveBridge()
        ..add('open', [const NativeReply(0)])
        ..add('status', [idle])
        ..add('history ${1 << 62}', [end, end])
        ..add('history 0', [
          const NativeReply(7),
          const NativeReply(
            0,
            NativeEvent(3, 6, 'First synthetic message', 65, 3, 1),
          ),
        ])
        ..add('history 1', [
          const NativeReply(15),
          const NativeReply(
            0,
            NativeEvent(3, 6, 'Second synthetic message', 65, 3, 2),
          ),
        ])
        ..add('history 2', [third]);
      final session = Session(bridge);
      await session.run('open');
      expect(session.historyHasMissing, isTrue);
      expect(session.messages.last, 'Third synthetic message');
      await session.run('resync');
      expect(session.historyHasMissing, isFalse);
      expect(session.messages, [
        'First synthetic message',
        'Second synthetic message',
        'Third synthetic message',
      ]);
      expect(bridge.calls.where((op) => op == 'history 2'), hasLength(1));
      session.dispose();
    },
  );

  test(
    'Resume reconciles missing tiles once and retains expired text',
    () async {
      final expiredId = 'ab' * 32;
      final missingId = 'cd' * 32;
      const empty = NativeReply(0, NativeEvent(5, 0, '', 65));
      final bridge = ReceiveBridge()
        ..add('open', [const NativeReply(0)])
        ..add('status', [const NativeReply(0, NativeEvent(1, 0, '', 1))])
        ..add('history ${1 << 62}', [empty, empty, empty])
        ..add('pending 0', [empty, empty, empty])
        ..add('send expired draft', [
          NativeReply(0, NativeEvent(2, 1, '', 65, 0, 0, expiredId)),
        ])
        ..add('send missing draft', [
          NativeReply(0, NativeEvent(2, 1, '', 65, 0, 0, missingId)),
        ])
        ..add('retry $expiredId', [
          NativeReply(0, NativeEvent(2, 9, '', 65, 0, 0, expiredId)),
        ])
        ..add('retry $missingId', [
          NativeReply(0, NativeEvent(2, 17, '', 65, 0, 0, missingId)),
        ]);
      final session = Session(bridge);
      await session.run('open');
      await session.run('send', 'expired draft');
      await session.run('send', 'missing draft');
      expect(session.pendingSends, hasLength(2));

      await session.run('resume');
      expect(bridge.calls.where((call) => call.startsWith('retry ')), [
        'retry $expiredId',
        'retry $missingId',
      ]);
      expect(session.pendingSends.single.id, expiredId);
      expect(session.pendingSends.single.text, 'expired draft');
      expect(session.pendingSends.single.expired, isTrue);

      await session.run('resume');
      expect(
        bridge.calls.where((call) => call.startsWith('retry ')),
        hasLength(2),
      );
      expect(session.pendingSends.single.text, 'expired draft');
      session.dispose();
    },
  );

  _testReconciliation();
}

void _testPollingRecovery() {
  testWidgets('TRY_LATER backs off to 30 seconds and resets after success', (
    tester,
  ) async {
    const ready = NativeReply(0, NativeEvent(5, 0, '', 73));
    const status = NativeReply(0, NativeEvent(1, 0, '', 73));
    const tryLater = NativeReply(7);
    const message = NativeReply(
      0,
      NativeEvent(3, 6, 'After refusal', 73, 1, 1),
    );
    final bridge = ReceiveBridge()
      ..add('login', [ready])
      ..add('fetch', [
        ...List.filled(7, tryLater),
        message,
        tryLater,
        ready,
        const NativeReply(9),
      ])
      ..add('status', List.filled(8, status))
      ..add('next', [ready])
      ..add('history ${1 << 62}', List.filled(10, ready));
    final session = Session(bridge, network: true);
    await tester.pumpWidget(MemoryApp(session: session));
    await session.run('login');

    int fetchCount() => bridge.calls.where((op) => op == 'fetch').length;
    await tester.pump(Session.pollInterval);
    await tester.pump();
    expect(fetchCount(), 1);
    expect(
      find.text('Development network account / authenticated'),
      findsOneWidget,
    );
    expect(find.textContaining('temporarily unavailable'), findsOneWidget);
    const tick = Duration(milliseconds: 1);
    for (final seconds in [1, 2, 4, 8, 16, 30, 30]) {
      final before = fetchCount();
      await tester.pump(Duration(seconds: seconds) - tick);
      expect(fetchCount(), before);
      await tester.pump(tick);
      await tester.pump();
      expect(fetchCount(), before + 1);
    }
    expect(find.text('After refusal'), findsOneWidget);
    expect(bridge.calls.where((op) => op == 'login'), hasLength(1));

    await tester.pump(Session.pollInterval);
    expect(fetchCount(), 9);
    await tester.pump(const Duration(seconds: 1) - tick);
    expect(fetchCount(), 9);
    await tester.pump(tick);
    expect(fetchCount(), 10);

    await tester.pump(Session.pollInterval);
    await tester.pump();
    expect(find.text('Disconnected.'), findsOneWidget);
    expect(
      find.text('Development network account / not authenticated'),
      findsOneWidget,
    );
    await tester.pump(const Duration(seconds: 2));
    expect(fetchCount(), 11);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('REJECTED ends polling even if native Status stays live', (
    tester,
  ) async {
    const ready = NativeReply(0, NativeEvent(5, 0, '', 73));
    const status = NativeReply(0, NativeEvent(1, 0, '', 73));
    final bridge = ReceiveBridge()
      ..add('login', [ready])
      ..add('fetch', List.filled(13, const NativeReply(8)))
      ..add('status', List.filled(13, status));
    final session = Session(bridge, network: true);
    try {
      await session.run('login');
      for (var i = 0; i < 12; i++) {
        await tester.pump(const Duration(seconds: 1));
      }
      expect(bridge.calls.where((op) => op == 'fetch'), hasLength(1));
      expect(session.connection, contains('not authenticated'));
    } finally {
      session.dispose();
    }
  });

  for (final recoveryOutcome in [0, 7, 9, 5]) {
    testWidgets('receive recovery after login, outcome $recoveryOutcome', (
      tester,
    ) async {
      const ready = NativeReply(0, NativeEvent(5, 0, '', 73));
      const message = NativeReply(
        0,
        NativeEvent(3, 6, 'After recovery', 73, 1, 1),
      );
      const refused = NativeReply(0, NativeEvent(4, 5, '', 73, 1, 1));
      final bridge = ReceiveBridge()
        ..add('login', [ready, ready])
        ..add('reconnect', [const NativeReply(0, NativeEvent(1, 0, '', 72))])
        ..add('history ${1 << 62}', [ready])
        ..add('fetch', [
          refused,
          recoveryOutcome == 0
              ? ready
              : NativeReply(0, NativeEvent(4, recoveryOutcome, '', 73, 1, 1)),
          message,
        ])
        ..add('next', [ready, ready, ready]);
      final session = Session(bridge, network: true);
      await session.run('login');
      await session.run('fetch');
      expect(session.blocked, isNotEmpty);
      await tester.pump(Session.pollInterval * 4);
      expect(bridge.calls.where((op) => op == 'fetch'), hasLength(1));

      await session.run('reconnect');
      await session.run('login');
      await tester.pump(Session.pollInterval);
      expect(bridge.calls.where((op) => op == 'fetch'), hasLength(2));
      await tester.pump(Session.pollInterval);
      if (recoveryOutcome == 5) {
        expect(session.blocked, isNotEmpty);
        expect(bridge.calls.where((op) => op == 'fetch'), hasLength(2));
      } else {
        expect(session.blocked, isEmpty);
        expect(session.messages, ['After recovery']);
      }
      session.dispose();
    });
  }

  test('full quarantine produces a specific receive warning', () async {
    final bridge = ReceiveBridge()
      ..add('fetch', [const NativeReply(0, NativeEvent(4, 5, '', 89))])
      ..add('next', [idle]);
    final session = Session(bridge, network: true);
    addTearDown(session.dispose);
    await session.run('fetch');
    expect(session.blocked, contains('quarantine is full'));
    expect(session.failure, isEmpty);
  });
}

void _testReconciliation() {
  testWidgets(
    'automatic retry reuses the id and backs off while the barrier fails',
    (tester) async {
      final id = 'cd' * 32;
      final bridge = ReceiveBridge()
        ..add('send synthetic draft', [
          NativeReply(0, NativeEvent(2, 1, '', 33, 0, 0, id)),
        ])
        ..add('retry $id', [
          const NativeReply(15),
          NativeReply(0, NativeEvent(2, 2, '', 65, 1, 1, id)),
        ]);
      final session = Session(bridge);
      await session.run('send', 'synthetic draft');
      await tester.pump(Session.pollInterval);
      expect(bridge.calls, ['send synthetic draft', 'retry $id']);
      await tester.pump(const Duration(seconds: 30));
      expect(bridge.calls, ['send synthetic draft', 'retry $id', 'retry $id']);
      expect(session.canRetrySend, isFalse);
      session.dispose();
    },
  );
  testWidgets('Open restores expired text without retrying it', (tester) async {
    const expiredCaption =
        'Delivery unconfirmed. Retries stopped. Your message may still arrive. '
        'Sending again may create a duplicate.';
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.resetPhysicalSize);
    addTearDown(tester.view.resetDevicePixelRatio);
    final firstId = 'aa' * 32;
    final secondId = 'bb' * 32;
    final bridge = ReceiveBridge()
      ..add('open', [const NativeReply(0)])
      ..add('status', [const NativeReply(0, NativeEvent(1, 0, '', 1))])
      ..add('history ${1 << 62}', [
        const NativeReply(0, NativeEvent(5, 0, '', 65)),
      ])
      ..add('pending 0', [
        NativeReply(0, NativeEvent(2, 1, 'first', 65, 2, 1, firstId)),
      ])
      ..add('pending 1', [
        NativeReply(
          0,
          NativeEvent(2, 9, 'Expired synthetic text', 65, 2, 2, secondId),
        ),
      ])
      ..add('pending 2', [const NativeReply(0, NativeEvent(5, 0, '', 65, 2))])
      ..add('retry $firstId', [
        NativeReply(0, NativeEvent(2, 2, '', 33, 1, 1, firstId)),
      ])
      ..add('retry $secondId', [
        NativeReply(0, NativeEvent(2, 9, '', 1, 0, 0, secondId)),
      ]);
    final session = Session(bridge);
    await tester.pumpWidget(MemoryApp(session: session));
    await session.run('open');
    await tester.pumpAndSettle();
    expect(bridge.calls, [
      'open',
      'history ${1 << 62}',
      'status',
      'pending 0',
      'pending 1',
      'pending 2',
      'retry $firstId',
    ]);
    await tester.scrollUntilVisible(
      find.text('Expired synthetic text'),
      150,
      scrollable: find.byType(Scrollable).first,
    );
    expect(find.text('Expired synthetic text'), findsOneWidget);
    expect(find.text(expiredCaption), findsOneWidget);
    expect(find.text('Send again'), findsOneWidget);

    bridge
      ..add('history ${1 << 62}', [
        const NativeReply(0, NativeEvent(5, 0, '', 65)),
      ])
      ..add('pending 0', [
        NativeReply(
          0,
          NativeEvent(2, 9, 'Expired synthetic text', 65, 1, 1, secondId),
        ),
      ])
      ..add('pending 1', [const NativeReply(0, NativeEvent(5, 0, '', 65, 1))])
      ..add('send Expired synthetic text', [
        NativeReply(0, NativeEvent(2, 1, '', 65, 0, 0, 'cc' * 32)),
      ])
      ..add('acknowledge_expired $secondId', [
        const NativeReply(0, NativeEvent(5, 0, '', 65)),
      ]);
    await session.run('resume');
    await tester.pumpAndSettle();
    expect(find.text(expiredCaption), findsOneWidget);
    expect(bridge.calls, isNot(contains('retry $secondId')));

    await tester.ensureVisible(find.text('Send again'));
    await tester.tap(find.text('Send again'));
    await tester.pumpAndSettle();
    expect(bridge.calls.sublist(bridge.calls.length - 2), [
      'send Expired synthetic text',
      'acknowledge_expired $secondId',
    ]);
    expect(session.pendingSends.single.id, 'cc' * 32);
    expect(session.pendingSends.single.text, 'Expired synthetic text');
    expect(find.text(expiredCaption), findsNothing);
  });

  test('Retry expiry keeps the text until a settled Dismiss', () async {
    final id = 'ab' * 32;
    final bridge = ReceiveBridge()
      ..add('send synthetic draft', [
        NativeReply(0, NativeEvent(2, 1, '', 65, 0, 0, id)),
      ])
      ..add('retry $id', [NativeReply(0, NativeEvent(2, 9, '', 65, 0, 0, id))])
      ..add('acknowledge_expired $id', [
        const NativeReply(15),
        const NativeReply(0, NativeEvent(5, 0, '', 65)),
      ]);
    final session = Session(bridge);
    await session.run('send', 'synthetic draft');
    await session.retrySend(id);
    expect(session.pendingSends.single.expired, isTrue);
    expect(session.pendingSends.single.text, 'synthetic draft');
    expect(session.canRetrySend, isFalse);

    await session.dismissExpired(id);
    expect(session.pendingSends.single.text, 'synthetic draft');
    expect(session.failure, contains('Could not dismiss'));
    await session.dismissExpired(id);
    expect(session.pendingSends, isEmpty);
    session.dispose();
  });

  test(
    'unsettled history probe waits for the next successful outer fetch',
    () async {
      final bridge = ReceiveBridge()
        ..add('fetch', [const NativeReply(15), idle])
        ..add('history ${1 << 62}', [
          const NativeReply(0, NativeEvent(5, 0, '', 1, 2)),
          idle,
        ])
        ..add('history 0', [first])
        ..add('history 1', [second]);
      final session = Session(bridge);
      await session.run('fetch');
      expect(session.messages, isEmpty);
      expect(bridge.calls, ['fetch', 'history ${1 << 62}']);
      await session.run('fetch');
      expect(session.messages, hasLength(2));
      session.dispose();
    },
  );
  test('unsettled recovery wakes only after an event with flag 6', () async {
    const empty = NativeReply(0, NativeEvent(5, 0, '', 65));
    const unsettled = NativeReply(0, NativeEvent(5, 0, '', 1, 2));
    const settledStatus = NativeReply(0, NativeEvent(1, 0, '', 65));
    final id = 'ef' * 32;
    final bridge = ReceiveBridge()
      ..add('open', [const NativeReply(0)])
      ..add('status', [unsettled, unsettled, settledStatus])
      ..add('pending 0', [empty])
      ..add('history ${1 << 62}', [unsettled, idle])
      ..add('history 0', [first])
      ..add('history 1', [second])
      ..add('send a draft', [
        NativeReply(0, NativeEvent(2, 1, '', 33, 0, 0, id)),
      ]);
    final session = Session(bridge);
    await session.run('open');
    await session.run('status');
    await session.run('send', 'a draft');
    expect(bridge.calls.where((op) => op.startsWith('history')), hasLength(1));
    await session.run('status');
    expect(
      bridge.calls.where((op) => op == 'history ${1 << 62}'),
      hasLength(2),
    );
    expect(session.messages, hasLength(2));
    session.dispose();
  });

  test('probe error recovery waits for an explicit outer retry', () async {
    const empty = NativeReply(0, NativeEvent(5, 0, '', 65));
    const status = NativeReply(0, NativeEvent(1, 0, '', 65));
    final bridge = ReceiveBridge()
      ..add('open', [const NativeReply(0)])
      ..add('status', [status, status])
      ..add('pending 0', [empty])
      ..add('history ${1 << 62}', [const NativeReply(16), empty]);
    final session = Session(bridge);
    await session.run('open');
    await session.run('status');
    expect(
      bridge.calls.where((op) => op == 'history ${1 << 62}'),
      hasLength(1),
    );
    await session.run('resync');
    expect(
      bridge.calls.where((op) => op == 'history ${1 << 62}'),
      hasLength(2),
    );
    session.dispose();
  });

  test(
    'incomplete pending listing defers retries and recollects from zero',
    () async {
      const empty = NativeReply(0, NativeEvent(5, 0, '', 65));
      const status = NativeReply(0, NativeEvent(1, 0, '', 65));
      final id = 'fa' * 32;
      final row = NativeReply(
        0,
        NativeEvent(2, 1, 'synthetic text', 65, 1, 1, id),
      );
      final bridge = ReceiveBridge()
        ..add('open', [const NativeReply(0)])
        ..add('status', [status, status])
        ..add('fetch', [empty])
        ..add('history ${1 << 62}', [empty, empty])
        ..add('pending 0', [row, row])
        ..add('pending 1', [
          const NativeReply(7),
          const NativeReply(0, NativeEvent(5, 0, '', 65, 1)),
        ])
        ..add('retry $id', [
          NativeReply(0, NativeEvent(2, 2, '', 65, 1, 1, id)),
        ]);
      final session = Session(bridge);
      await session.run('open');
      await session.run('status');
      expect(bridge.calls.where((op) => op.startsWith('retry')), isEmpty);
      await session.run('fetch');
      expect(
        bridge.calls.where(
          (op) => op.startsWith('pending') || op.startsWith('retry'),
        ),
        ['pending 0', 'pending 1', 'pending 0', 'pending 1', 'retry $id'],
      );
      session.dispose();
    },
  );
}
