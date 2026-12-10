import 'dart:convert';
import 'dart:ffi';
import 'dart:isolate';
import 'dart:typed_data';

// Only the versioned U7a local ABI record is decoded here. No wire objects.
class NativeEvent {
  const NativeEvent(
    this.kind,
    this.outcome,
    this.text,
    this.flags, [
    this.ordinal = 0,
    this.seq = 0,
    this.id,
  ]);
  final int kind, outcome, flags, ordinal, seq;
  final String text;
  final String? id;
  String? get logicalId => kind == 2 ? id : null;
  bool get receiveHeldBack => kind == 4 && flags & (1 << 4) != 0;
  bool get settled => flags & (1 << 6) != 0;
  bool get unconfirmedSend =>
      kind == 2 && outcome == 1 && flags & (1 << 5) != 0;
  // V2-REQ-002: all invitation failures share outcome 11. Flag 4 is a
  // local expiry hint only in invitation events.
  bool get invitationUnusable => kind == 6 && outcome == 11;
  bool get invitationClockHint => invitationUnusable && flags & 4 != 0;
  static NativeEvent decode(Uint8List bytes) {
    if (bytes.length < 64 || bytes.length > 16448) {
      throw const FormatException('Invalid native event');
    }
    final d = ByteData.sublistView(bytes);
    final kind = d.getUint16(2, Endian.little);
    final outcome = d.getUint32(4, Endian.little);
    final flags = d.getUint32(60, Endian.little);
    final seq = d.getUint64(40, Endian.little);
    final total = d.getUint64(48, Endian.little);
    final length = d.getUint32(56, Endian.little);
    final pendingRow =
        kind == 2 && (outcome == 1 || outcome == 9) && seq > 0 && seq <= total;
    if (d.getUint16(0, Endian.little) != 2 ||
        kind < 1 ||
        kind > 7 ||
        length != bytes.length - 64 ||
        (kind != 3 && !pendingRow && length != 0) ||
        (kind == 3 && (seq <= 0 || seq > total))) {
      throw const FormatException('Invalid native event');
    }
    String? id;
    final rawId = Uint8List.sublistView(bytes, 8, 40);
    if (rawId.any((byte) => byte != 0)) {
      id = rawId.map((byte) => byte.toRadixString(16).padLeft(2, '0')).join();
    }
    if (kind == 2 && outcome == 1 && id == null) {
      throw const FormatException('Missing pending send id');
    }
    return NativeEvent(
      kind,
      outcome,
      utf8.decode(bytes.sublist(64)),
      flags,
      total,
      seq,
      id,
    );
  }
}

class NativeReply {
  const NativeReply(
    this.status, [
    this.event,
    this.handle,
    this.loginStage,
    this.ffiFailure = false,
  ]);
  final bool ffiFailure;
  final int? loginStage;
  final int? handle;
  final int status;
  final NativeEvent? event;
}

abstract interface class Bridge {
  Future<NativeReply> call(String operation, [String text = '']);
}

typedef _CallC =
    Uint32 Function(
      Uint64,
      Pointer<Uint8>,
      Size,
      Pointer<Uint8>,
      Size,
      Pointer<Size>,
    );
typedef _Call =
    int Function(int, Pointer<Uint8>, int, Pointer<Uint8>, int, Pointer<Size>);
typedef _AllocC = Pointer<Void> Function(Size, Size);
typedef _Alloc = Pointer<Void> Function(int, int);
typedef _FreeC = Void Function(Pointer<Void>);
typedef _Free = void Function(Pointer<Void>);

// Commands run serially away from the UI. No Rust callback or pointer crosses
// isolates. A provisioned handle belongs to native bootstrap, never to Dart keys.
class NativeBridge implements Bridge {
  NativeBridge({this.handle = 0, this.loginDiagnostics = false});
  final bool loginDiagnostics;
  int handle;
  Future<void> _tail = Future.value();
  @override
  Future<NativeReply> call(String operation, [String text = '']) {
    final next = _tail.then((_) async {
      if (operation == 'reset' && handle != 0) {
        final closed = await _run(handle, 'close', '', loginDiagnostics);
        if (closed.status != 0 && closed.status != 5) return closed;
        handle = 0;
      }
      if ((operation == 'create' || operation == 'open') && handle != 0) {
        return const NativeReply(6);
      }
      final reply = await _run(handle, operation, text, loginDiagnostics);
      if (operation == 'close' && reply.status == 5) handle = 0;
      if (reply.status == 0) {
        if (reply.handle != null) handle = reply.handle!;
        if (operation == 'close') handle = 0;
      }
      return reply;
    });
    _tail = next.then<void>((_) {}, onError: (Object _) {});
    return next;
  }

  // Explicit network entry point only. Reject every unknown field/value.
  static NativeReply decodeLoginDiagnostic(Uint8List bytes) {
    if (bytes.length != 64) throw const FormatException('Invalid diagnostic');
    final d = ByteData.sublistView(bytes);
    final stage = d.getUint64(40, Endian.little);
    final status = d.getUint64(48, Endian.little);
    final code = stage;
    if (d.getUint16(0, Endian.little) != 2 ||
        d.getUint16(2, Endian.little) != 8 ||
        d.getUint32(4, Endian.little) != 5 ||
        bytes.sublist(8, 40).any((b) => b != 0) ||
        d.getUint32(56, Endian.little) != 0 ||
        d.getUint32(60, Endian.little) != 8 ||
        code < 1 ||
        code > 11 ||
        status < 1 ||
        status > 16 ||
        status == 14) {
      throw const FormatException('Invalid diagnostic');
    }
    return NativeReply(status, null, null, stage);
  }

  static Future<NativeReply> _run(
    int id,
    String op,
    String text,
    bool diagnostics,
  ) => Isolate.run(() => _invoke(id, op, text, diagnostics));

  static NativeReply _invoke(
    int handle,
    String op,
    String text,
    bool diagnostics,
  ) {
    if (!{
      'status',
      'login',
      'send',
      'retry',
      'acknowledge_expired',
      'fetch',
      'next',
      'cancel',
      'reconnect',
      'history',
      'pending',
      'create',
      'open',
      'reset',
      'close',
    }.contains(op)) {
      return const NativeReply(11);
    }
    final takesLogicalId = op == 'retry' || op == 'acknowledge_expired';
    if (takesLogicalId &&
        (text.length != 64 || !RegExp(r'^[0-9a-f]{64}$').hasMatch(text))) {
      return const NativeReply(1, null, null, null, true);
    }
    final input = switch (op) {
      'history' || 'pending' =>
        (ByteData(8)..setUint64(0, int.tryParse(text) ?? 0, Endian.little))
            .buffer
            .asUint8List(),
      'retry' || 'acknowledge_expired' => Uint8List.fromList([
        for (var i = 0; i < text.length; i += 2)
          int.parse(text.substring(i, i + 2), radix: 16),
      ]),
      _ => Uint8List.fromList(utf8.encode(text)),
    };
    if (input.length > 16384 || (op == 'send' && input.isEmpty)) {
      input.fillRange(0, input.length, 0);
      return const NativeReply(1, null, null, null, true);
    }
    Pointer<Uint8> src = nullptr, dst = nullptr;
    Pointer<Size> written = nullptr;
    _Free? free;
    try {
      final libc = DynamicLibrary.process();
      final alloc = libc.lookupFunction<_AllocC, _Alloc>('calloc');
      free = libc.lookupFunction<_FreeC, _Free>('free');
      src = alloc(input.isEmpty ? 1 : input.length, 1).cast();
      dst = alloc(16448, 1).cast();
      written = alloc(1, sizeOf<Size>()).cast();
      if (src == nullptr || dst == nullptr || written == nullptr) {
        return const NativeReply(4, null, null, null, true);
      }
      src.asTypedList(input.length).setAll(0, input);
      final lib = DynamicLibrary.open('libsigrelay_native.so');
      if (op == 'close') {
        final close = lib
            .lookupFunction<Uint32 Function(Uint64), int Function(int)>(
              'sigrelay_v2dev_abi_v1_close',
            );
        return NativeReply(close(handle));
      }
      final provisioning = {'open', 'create', 'reset'}.contains(op);
      final call = lib.lookupFunction<_CallC, _Call>(
        provisioning
            ? 'sigrelay_v2dev_abi_v1_provision'
            : 'sigrelay_v2dev_abi_v1_$op',
      );
      final action = op == 'create'
          ? 1
          : op == 'reset'
          ? 2
          : 0;
      final status = call(
        provisioning ? action : handle,
        src,
        input.length,
        dst,
        16448,
        written,
      );
      if (status != 0) return NativeReply(status);
      final length = written.value;
      if (provisioning) {
        if (length != 8) return const NativeReply(4, null, null, null, true);
        return NativeReply(0, null, dst.cast<Uint64>().value);
      }
      if (length < 64 || length > 16448)
        return const NativeReply(4, null, null, null, true);
      final bytes = dst.asTypedList(length);
      if (diagnostics &&
          op == 'login' &&
          length == 64 &&
          ByteData.sublistView(bytes).getUint16(2, Endian.little) == 8) {
        return decodeLoginDiagnostic(bytes);
      }
      return NativeReply(0, NativeEvent.decode(bytes));
    } catch (_) {
      // No exceptions or native diagnostics containing text enter UI/logs.
      return const NativeReply(7, null, null, null, true);
    } finally {
      if (src != nullptr)
        src.asTypedList(input.length).fillRange(0, input.length, 0);
      if (dst != nullptr) dst.asTypedList(16448).fillRange(0, 16448, 0);
      input.fillRange(0, input.length, 0);
      if (free != null) {
        if (src != nullptr) free(src.cast());
        if (dst != nullptr) free(dst.cast());
        if (written != nullptr) free(written.cast());
      }
    }
  }
}
