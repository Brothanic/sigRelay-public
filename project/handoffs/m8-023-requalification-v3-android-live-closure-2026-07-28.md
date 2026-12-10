# M8-023 requalification-v3 Android/arm64 live closure

The exact bounded and unaccepted package remains:

`2074dc42da357c498993618cf01af509355ae190831820af89f04d95e8ddf43aaea338a011add902f6550c177529405e`

Its ordinary-runtime status remains `REJECT`. This Android lane does not accept
the package, enable a runtime or transport path, prove the complete protocol
state machine, or substitute for Windows and six-root review.

## Harness closure

The first launch gate correctly rejected the Android scaffold before device
access. Two independent audits found that pinning constants alone was
insufficient. The final reviewed harness now binds:

- the exact package digest, 904-file artifact closure, bounded manifest status,
  CIRCL root, and Rust-provenance root;
- the exact eighteen-file provenance source closure, including
  `scripts/test_provenance.py`;
- the clean upstream-synchronized source commit with replacement refs rejected;
- Android platform, package, provenance, historical owner, Gradle wrapper, and
  all 904 artifact bytes and Git modes;
- an exact six-file external candidate published by same-filesystem exclusive
  atomic rename;
- descriptor-relative, inode-safe cleanup under parent and entry path swaps;
- one operation-scoped ADB executable identity, including dispatch and resolved
  paths, bytes, device/inode, and version around every live command.

The two focused review blockers were fixed before recording: a cleanup
check-to-path-delete race and ADB re-resolution that could misattribute live
observations. Final harness review returned `SHIP` with all original findings
handled and none pending or rejected.

Harness repair commit:

`c43e7630c282b83af8c1744af5f34517844aa911`

Exact Gradle wrapper source-closure commit:

`7771991475c4aac8368d55f2cca2e2d0bf3a599b`

The tracked launcher and wrapper JAR are byte-identical to the Flutter 3.41.6
installed artifacts. Their retained build claim remains partial, same-host,
non-hermetic, and not authenticated attestation.

## Live evidence

A fresh source-commit self-test passed:

- 10 seal/tamper cases;
- 13 resealed semantic cases;
- 12 live/race cases.

The canonical record then published exactly six `0644` evidence files. Its
evidence-only commit is:

`70164286c726a526d27ce1abd35be4f11691ee4c`

Fresh Android/arm64 root:

`a77e0e88835868752bb88e6da1a35b7c890906d7898826e50f1200c3d6a532f0587139f49f67db0bb93f4164ee0a0292  LIVE_ANDROID`

Public postcommit verification passed:

- clean synchronized Git state and exact source-to-evidence ancestry;
- exact six-file evidence-only delta and committed-byte/mode equality;
- 37/37 source rows and 904/904 package artifacts;
- byte-identical clean APK rebuild and retained APK replay;
- canonical receipt chain, APK/JNI/signature/provider/package bindings, and
  independent external-root reconstruction;
- read-only evidence immutability;
- qualification package/process removal and host/device scratch cleanup.

Independent retained-evidence review returned `SHIP` with no critical, high,
medium, or low findings. The Android root is suitable to preserve unchanged for
the later six-root review.

## Still open

- fresh Windows/x64 live evidence on the actual Windows machine;
- pinning the Windows-evidence commit;
- complete six-root canonical combination and independent full-successor review;
- The project owner's separate acceptance of the eventual exact combined digest.

The optional receiver-readiness carrier expansion remains a separate contract
decision. Crypto Wave 2 remains stopped.
