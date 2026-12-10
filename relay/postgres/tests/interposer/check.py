"""Bounded C8 interposer self-check; output artifacts stay in the supplied lane build directory."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time


def check(out):
    out.mkdir(parents=True, exist_ok=False)
    source = Path(__file__).with_name('io_fault.c')
    library = out / ('io_fault.dylib' if sys.platform == 'darwin' else 'io_fault.so')
    flags = ['-dynamiclib'] if sys.platform == 'darwin' else ['-shared', '-fPIC']
    subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', *flags, str(source), '-o', str(library)],
                   check=True, timeout=30, capture_output=True)
    helper = out / 'helper.c'
    helper.write_text('''#include <fcntl.h>
#include <string.h>
#include <unistd.h>
int main(int argc, char **argv) {
 if (argc != 3) return 2;
 if (!strcmp(argv[1], "unlink")) return unlink(argv[2]) ? 1 : 0;
 if (!strcmp(argv[1], "truncate")) return truncate(argv[2], 0) ? 1 : 0;
 int fd = open(argv[2], O_RDWR);
 if (fd < 0) return 2;
 int rc = ftruncate(fd, 0); close(fd); return rc ? 1 : 0;
}
''')
    executable = out / 'helper'
    subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', str(helper), '-o', str(executable)],
                   check=True, timeout=30, capture_output=True)
    env = dict(os.environ, SIGRELAY_IO_FAULT=str(out))
    env['DYLD_INSERT_LIBRARIES' if sys.platform == 'darwin' else 'LD_PRELOAD'] = str(library)
    results = []
    for operation in ('unlink', 'truncate', 'ftruncate'):
        for phase in ('before', 'after'):
            for action in ('stop', 'fail'):
                target = out / 'target'
                target.write_bytes(b'fixed-public-fixture')
                fired = out / 'fired'
                fired.unlink(missing_ok=True)
                (out / 'arm').write_text(f'{operation} {phase} {action} {target}\n')
                child = subprocess.Popen([str(executable), operation, str(target)], env=env)
                try:
                    until = time.monotonic() + 5
                    while not fired.exists() and child.poll() is None and time.monotonic() < until:
                        time.sleep(0.01)
                    assert fired.exists(), 'interposer did not fire'
                    changed = not target.exists() if operation == 'unlink' else target.stat().st_size == 0
                    assert changed == (phase == 'after'), 'wrong syscall boundary'
                    if action == 'stop':
                        child.kill()
                    code = child.wait(timeout=5)
                    assert code == (-signal.SIGKILL if action == 'stop' else 1), 'wrong injected outcome'
                    results.append({'operation': operation, 'phase': phase, 'action': action, 'pass': True})
                finally:
                    if child.poll() is None:
                        child.kill()
                    child.wait(timeout=5)
    (out / 'results.json').write_text(json.dumps(results, indent=2) + '\n')
    print('interposer: 12/12 boundaries passed')


if __name__ == '__main__':
    check(Path(sys.argv[1]).resolve())
