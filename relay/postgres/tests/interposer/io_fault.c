/* C8 test-only syscall seam. An exact pathname is armed by the controller;
 * one process claims it atomically before raising SIGSTOP. The controller
 * must resume or kill/reap that process. Never linked into a product binary. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static int point(const char *operation, const char *when, const char *path) {
    int saved = errno;
    const char *root = getenv("SIGRELAY_IO_FAULT");
    char arm[PATH_MAX], fired[PATH_MAX], wanted[PATH_MAX], op[16], phase[16], action[16];
    if (!root || root[0] != '/' || !path) goto done;
    if (snprintf(arm, sizeof arm, "%s/arm", root) >= (int)sizeof arm ||
        snprintf(fired, sizeof fired, "%s/fired", root) >= (int)sizeof fired) goto done;
    FILE *f = fopen(arm, "r");
    if (!f) goto done;
    int valid = fscanf(f, "%15s %15s %15s %1023s", op, phase, action, wanted) == 4;
    fclose(f);
    if (!valid || strcmp(op, operation) || strcmp(phase, when) || strcmp(wanted, path)) goto done;
    /* rename makes a single winner across all PostgreSQL backends. */
    if (rename(arm, fired)) goto done;
    fprintf(stderr, "C8_IO %s %s\n", operation, when);
    if (!strcmp(action, "fail")) { errno = EIO; return 1; }
    char paused[PATH_MAX];
    if (snprintf(paused, sizeof paused, "%s/paused", root) >= (int)sizeof paused) goto done;
    FILE *receipt = fopen(paused, "w");
    if (!receipt) goto done;
    fprintf(receipt, "%ld\n", (long)getpid());
    fclose(receipt);
    raise(SIGSTOP);
done:
    errno = saved;
    return 0;
}

#ifdef __APPLE__
#define REPLACE(fn) \
    __attribute__((used)) static struct { const void *replacement; const void *original; } \
    interpose_##fn __attribute__((section("__DATA,__interpose"))) = { (const void *)c8_##fn, (const void *)fn }
#else
#define c8_unlink unlink
#define c8_ftruncate ftruncate
#define c8_truncate truncate
#define REPLACE(fn)
#endif

int c8_unlink(const char *path) {
#ifdef __APPLE__
    int (*real)(const char *) = unlink;
#else
    int (*real)(const char *) = dlsym(RTLD_NEXT, "unlink");
#endif
    if (!real) { errno = ENOSYS; return -1; }
    if (point("unlink", "before", path)) return -1;
    int rc = real(path);
    if (rc == 0 && point("unlink", "after", path)) return -1;
    return rc;
}
REPLACE(unlink);

int c8_ftruncate(int fd, off_t length) {
#ifdef __APPLE__
    int (*real)(int, off_t) = ftruncate;
#else
    int (*real)(int, off_t) = dlsym(RTLD_NEXT, "ftruncate");
#endif
    char path[PATH_MAX];
    if (!real) { errno = ENOSYS; return -1; }
    path[0] = '\0';
#ifdef __APPLE__
    if (fcntl(fd, F_GETPATH, path)) path[0] = '\0';
#else
    char link[64];
    snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, sizeof path - 1);
    if (n >= 0) path[n] = '\0';
#endif
    if (length == 0 && point("ftruncate", "before", path)) return -1;
    int rc = real(fd, length);
    if (rc == 0 && length == 0 && point("ftruncate", "after", path)) return -1;
    return rc;
}
REPLACE(ftruncate);

int c8_truncate(const char *path, off_t length) {
#ifdef __APPLE__
    int (*real)(const char *, off_t) = truncate;
#else
    int (*real)(const char *, off_t) = dlsym(RTLD_NEXT, "truncate");
#endif
    if (!real) { errno = ENOSYS; return -1; }
    if (length == 0 && point("truncate", "before", path)) return -1;
    int rc = real(path, length);
    if (rc == 0 && length == 0 && point("truncate", "after", path)) return -1;
    return rc;
}
REPLACE(truncate);
