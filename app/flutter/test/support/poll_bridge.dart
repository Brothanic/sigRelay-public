import 'dart:async';
import 'package:sigrelay_memory/bridge.dart';

const idle = NativeReply(0, NativeEvent(5, 0, '', 9));
const admitted = NativeReply(0, NativeEvent(2, 2, '', 9));

class PollBridge implements Bridge {
  final operations = <String>[];
  final sent = <String>[];
  final fetch = Completer<NativeReply>();
  final send = Completer<NativeReply>();
  Completer<NativeReply>? next;
  Completer<NativeReply>? login;
  int active = 0;
  int maxActive = 0;

  @override
  Future<NativeReply> call(String op, [String text = '']) async {
    operations.add(op);
    active++;
    if (active > maxActive) maxActive = active;
    try {
      if (op == 'close') return const NativeReply(0);
      if (op == 'fetch') return await fetch.future;
      if (op == 'next' && next != null) return await next!.future;
      if (op == 'login' && login != null) return await login!.future;
      if (op == 'send') {
        sent.add(text);
        return await send.future;
      }
      return idle;
    } finally {
      active--;
    }
  }
}

class CloseBridge extends PollBridge {
  Completer<NativeReply>? closing;
  @override
  Future<NativeReply> call(String op, [String text = '']) {
    if (op == 'close') {
      operations.add(op);
      return closing?.future ?? Future.value(const NativeReply(0));
    }
    return super.call(op, text);
  }
}
