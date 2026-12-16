#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static int fsync_fail;

int rename(const char *from, const char *to) {
    static int (*real)(const char *, const char *);
    int r;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "rename");
    r = real(from, to);
    if (r == 0 && to != NULL) {
        const char *at = getenv("BLT_TEST_ACCEPT_FAIL_AT");
        if (at != NULL && strcmp(to, at) == 0) {
            const char *code = getenv("BLT_TEST_ACCEPT_EXIT");
            if (code != NULL)
                _exit(atoi(code));
            if (getenv("BLT_TEST_ACCEPT_FSYNC_EIO") != NULL)
                fsync_fail = 1;
        }
    }
    return r;
}

int fsync(int fd) {
    static int (*real)(int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "fsync");
    if (fsync_fail) {
        fsync_fail = 0;
        errno = EIO;
        return -1;
    }
    return real(fd);
}
