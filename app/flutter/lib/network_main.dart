// Explicit build entry point; native compiled configuration owns all trust.
// No Dart define, URI, Intent extra, or settings can change the native endpoint.
import 'package:flutter/material.dart';
import 'bridge.dart';
import 'main.dart';
import 'network_session.dart';

void main() => runApp(
  MemoryApp(session: NetworkSession(NativeBridge(loginDiagnostics: true))),
);
