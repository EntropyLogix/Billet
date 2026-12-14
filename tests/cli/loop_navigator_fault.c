#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <unistd.h>

static int staged_source(const char *from) {
    size_t len;
    if (from == NULL || strstr(from, ".tmp.") == NULL)
        return 0;
    len = strlen(from);
    return !(len >= 4 && strcmp(from + len - 4, ".old") == 0);
}

int rename(const char *from, const char *to) {
    static int (*real)(const char *, const char *);
    const char *at;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "rename");
    if (to == NULL || !staged_source(from))
        return real(from, to);
    at = getenv("BLT_TEST_NAV_PAUSE_AT");
    if (at != NULL && strcmp(to, at) == 0) {
        char byte;
        fputs("nav-paused\n", stderr);
        fflush(stderr);
        if (read(STDIN_FILENO, &byte, 1) != 1) {
            errno = EIO;
            return -1;
        }
    }
    {
        const char *after = getenv("BLT_TEST_NAV_FAIL_AFTER");
        at = getenv("BLT_TEST_NAV_FAIL_AT");
        if (at != NULL && after != NULL && strcmp(to, at) == 0
            && access(after, F_OK) == 0) {
            errno = EIO;
            return -1;
        }
    }
    return real(from, to);
}

int flock(int fd, int op) {
    static int (*real)(int, int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "flock");
    if (op == LOCK_EX && getenv("BLT_TEST_NAV_OBSERVE_LOCK") != NULL) {
        if (real(fd, op | LOCK_NB) == 0) {
            fputs("nav-not-blocked\n", stderr);
            fflush(stderr);
            return 0;
        }
        if (errno == EWOULDBLOCK) {
            fputs("nav-blocked\n", stderr);
            fflush(stderr);
            return real(fd, op);
        }
        return -1;
    }
    return real(fd, op);
}
