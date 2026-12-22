#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

ssize_t read(int fd, void *buf, size_t count) {
    static ssize_t (*real)(int, void *, size_t);
    static int paused;
    const char *at = getenv("BLT_TEST_NAV_READ_FAIL_AT");
    const char *pause_at = getenv("BLT_TEST_NAV_READ_PAUSE_AT");
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "read");
    if (at != NULL || (!paused && pause_at != NULL)) {
        char link[64];
        char path[PATH_MAX];
        snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t len = readlink(link, path, sizeof(path));
        if (len >= 0 && (size_t)len < sizeof(path)) {
            path[len] = '\0';
            if (at != NULL && strcmp(path, at) == 0) {
                errno = EACCES;
                return -1;
            }
            if (!paused && pause_at != NULL && strcmp(path, pause_at) == 0) {
                ssize_t got = real(fd, buf, count);
                if (got > 0) {
                    char byte;
                    paused = 1;
                    fputs("nav-read-paused\n", stderr);
                    fflush(stderr);
                    if (real(STDIN_FILENO, &byte, 1) != 1) {
                        errno = EIO;
                        return -1;
                    }
                }
                return got;
            }
        }
    }
    return real(fd, buf, count);
}

static int staged_source(const char *from) {
    size_t len;
    if (from == NULL || strstr(from, ".tmp.") == NULL)
        return 0;
    len = strlen(from);
    return !(len >= 4 && strcmp(from + len - 4, ".old") == 0);
}

static int active_renames;

static int pause_here(void) {
    char byte;
    fputs("nav-paused\n", stderr);
    fflush(stderr);
    if (read(STDIN_FILENO, &byte, 1) != 1) {
        errno = EIO;
        return 1;
    }
    return 0;
}

static int ends_with(const char *text, const char *suffix) {
    size_t len;
    size_t tail;
    if (text == NULL || suffix == NULL)
        return 0;
    len = strlen(text);
    tail = strlen(suffix);
    return len >= tail && strcmp(text + len - tail, suffix) == 0;
}

static int reject_target(const char *path) {
    const char *at;
    if (path == NULL)
        return 0;
    at = getenv("BLT_TEST_NAV_PAUSE_AT");
    if (at != NULL && strcmp(path, at) == 0 && pause_here())
        return 1;
    {
        const char *after = getenv("BLT_TEST_NAV_FAIL_AFTER");
        const char *missing = getenv("BLT_TEST_NAV_FAIL_IF_MISSING");
        at = getenv("BLT_TEST_NAV_FAIL_AT");
        if (at != NULL && strcmp(path, at) == 0
            && ((after != NULL && access(after, F_OK) == 0)
                || (missing != NULL && access(missing, F_OK) != 0
                    && errno == ENOENT))) {
            errno = EIO;
            return 1;
        }
    }
    return 0;
}

static int reject_publish(const char *from, const char *to) {
    if (to == NULL || !staged_source(from))
        return 0;
    return reject_target(to);
}

static int reject_create(const char *path, int flags) {
    if ((flags & O_CREAT) == 0 || (flags & O_EXCL) == 0)
        return 0;
    return reject_target(path);
}

static int pause_open(const char *path, int flags) {
    static int paused;
    const char *at = getenv("BLT_TEST_NAV_OPEN_PAUSE_AT");
    if (paused || at == NULL || (flags & O_ACCMODE) != O_RDONLY || strcmp(path, at) != 0)
        return 0;
    paused = 1;
    (void)pause_here();
    return 1;
}

static int finish_open(int fd, int paused) {
    if (paused && fd < 0 && errno == ENOENT) {
        int saved = errno;
        (void)pause_here();
        errno = saved;
    }
    return fd;
}

int open(const char *path, int flags, ...) {
    static int (*real)(const char *, int, ...);
    mode_t mode = 0;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "open");
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = va_arg(ap, mode_t);
        va_end(ap);
    }
    if (reject_create(path, flags))
        return -1;
    if (flags & O_CREAT)
        return real(path, flags, mode);
    {
        int paused = pause_open(path, flags);
        return finish_open(real(path, flags), paused);
    }
}

int open64(const char *path, int flags, ...) {
    static int (*real)(const char *, int, ...);
    mode_t mode = 0;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "open64");
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = va_arg(ap, mode_t);
        va_end(ap);
    }
    if (reject_create(path, flags))
        return -1;
    if (flags & O_CREAT)
        return real(path, flags, mode);
    {
        int paused = pause_open(path, flags);
        return finish_open(real(path, flags), paused);
    }
}

int openat(int dirfd, const char *path, int flags, ...) {
    static int (*real)(int, const char *, int, ...);
    mode_t mode = 0;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "openat");
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = va_arg(ap, mode_t);
        va_end(ap);
    }
    if (reject_create(path, flags))
        return -1;
    if (flags & O_CREAT)
        return real(dirfd, path, flags, mode);
    return real(dirfd, path, flags);
}

int openat64(int dirfd, const char *path, int flags, ...) {
    static int (*real)(int, const char *, int, ...);
    mode_t mode = 0;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "openat64");
    if (flags & O_CREAT) {
        va_list ap;
        va_start(ap, flags);
        mode = va_arg(ap, mode_t);
        va_end(ap);
    }
    if (reject_create(path, flags))
        return -1;
    if (flags & O_CREAT)
        return real(dirfd, path, flags, mode);
    return real(dirfd, path, flags);
}

int rename(const char *from, const char *to) {
    static int (*real)(const char *, const char *);
    int rc;
    const char *active;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "rename");
    if (reject_publish(from, to))
        return -1;
    if (ends_with(from, ".tmp.new") && ends_with(to, ".tmp.active")) {
        active_renames++;
        active = getenv("BLT_TEST_NAV_PAUSE_ACTIVE");
        if (active != NULL && atoi(active) == active_renames && pause_here())
            return -1;
    }
    rc = real(from, to);
    if (rc == 0) {
        if (ends_with(from, ".tmp.new") && ends_with(to, ".tmp.active")) {
            const char *after_active = getenv("BLT_TEST_NAV_AFTER_ACTIVE");
            if (after_active != NULL && atoi(after_active) == active_renames)
                (void)pause_here();
        }
        const char *after = getenv("BLT_TEST_NAV_AFTER_RENAME_AT");
        if (after != NULL && to != NULL && strcmp(to, after) == 0 && pause_here())
            return -1;
    }
    return rc;
}

int statx(int dirfd, const char *path, int flags, unsigned int mask,
          struct statx *buf) {
    static int (*real)(int, const char *, int, unsigned int, struct statx *);
    const char *check = getenv("BLT_TEST_NAV_PAUSE_CHECK_AT");
    const char *fail = getenv("BLT_TEST_NAV_STATX_FAIL_AT");
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "statx");
    if (check != NULL && active_renames >= 2 && path != NULL
        && strcmp(path, check) == 0 && pause_here())
        return -1;
    if (fail != NULL && path != NULL && strcmp(path, fail) == 0) {
        errno = EIO;
        return -1;
    }
    return real(dirfd, path, flags, mask, buf);
}

int renameat2(int fromdir, const char *from, int todir, const char *to,
              unsigned int flags) {
    static int (*real)(int, const char *, int, const char *, unsigned int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "renameat2");
    if (getenv("BLT_TEST_NAV_NO_NOREPLACE") != NULL) {
        errno = EOPNOTSUPP;
        return -1;
    }
    if (reject_publish(from, to))
        return -1;
    return real(fromdir, from, todir, to, flags);
}

static int refuse_links(void) {
    if (getenv("BLT_TEST_NAV_NO_LINKS") != NULL) {
        errno = EOPNOTSUPP;
        return 1;
    }
    return 0;
}

int link(const char *from, const char *to) {
    static int (*real)(const char *, const char *);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "link");
    if (refuse_links() || reject_publish(from, to))
        return -1;
    return real(from, to);
}

int linkat(int olddirfd, const char *from, int newdirfd, const char *to, int flags) {
    static int (*real)(int, const char *, int, const char *, int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "linkat");
    if (refuse_links() || reject_publish(from, to))
        return -1;
    return real(olddirfd, from, newdirfd, to, flags);
}

int rmdir(const char *path) {
    static int (*real)(const char *);
    const char *at = getenv("BLT_TEST_NAV_PRUNE_FAIL_AT");
    const char *pause_at = getenv("BLT_TEST_NAV_RMDIR_PAUSE_AT");
    const char *before_at = getenv("BLT_TEST_NAV_BEFORE_RMDIR_PAUSE_AT");
    int rc;
    if (at != NULL && strcmp(path, at) == 0) {
        errno = EIO;
        return -1;
    }
    if (before_at != NULL && strcmp(path, before_at) == 0)
        (void)pause_here();
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "rmdir");
    rc = real(path);
    if (rc == 0 && pause_at != NULL && strcmp(path, pause_at) == 0)
        (void)pause_here();
    return rc;
}

static void pause_after_unlink(const char *path, int rc) {
    const char *at = getenv("BLT_TEST_NAV_PAUSE_UNLINK_AT");
    size_t len;
    if (rc != 0 || at == NULL || path == NULL)
        return;
    len = strlen(at);
    if (strlen(path) == len + 11 && strncmp(path, at, len) == 0
        && strncmp(path + len, ".tmp.", 5) == 0)
        (void)pause_here();
}

int unlink(const char *path) {
    static int (*real)(const char *);
    int rc;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "unlink");
    rc = real(path);
    pause_after_unlink(path, rc);
    return rc;
}

int unlinkat(int dirfd, const char *path, int flags) {
    static int (*real)(int, const char *, int);
    int rc;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "unlinkat");
    rc = real(dirfd, path, flags);
    pause_after_unlink(path, rc);
    return rc;
}

static int fd_path(int fd, char *path, size_t size) {
    char link[64];
    ssize_t len;
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    len = readlink(link, path, size);
    if (len < 0 || (size_t)len >= size)
        return 0;
    path[len] = '\0';
    return 1;
}

static void pause_sync(int fd) {
    static int paused;
    char path[PATH_MAX];
    const char *at = getenv("BLT_TEST_NAV_FSYNC_PAUSE_AT");
    if (!paused && at != NULL && fd_path(fd, path, sizeof(path))
        && strncmp(path, at, strlen(at)) == 0) {
        paused = 1;
        (void)pause_here();
    }
}

int fsync(int fd) {
    static int (*real)(int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "fsync");
    pause_sync(fd);
    return real(fd);
}

int fdatasync(int fd) {
    static int (*real)(int);
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "fdatasync");
    pause_sync(fd);
    return real(fd);
}

static int env_count(const char *name) {
    const char *text = getenv(name);
    return text == NULL ? 1 : atoi(text);
}

int flock(int fd, int op) {
    static int (*real)(int, int);
    static int pauses;
    char path[PATH_MAX];
    const char *pause_at = getenv("BLT_TEST_NAV_FLOCK_PAUSE_AT");
    int pause_path = pause_at != NULL && fd_path(fd, path, sizeof(path))
        && strcmp(path, pause_at) == 0;
    int rc;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "flock");
    if (op == LOCK_EX && getenv("BLT_TEST_NAV_OBSERVE_LOCK") != NULL) {
        rc = real(fd, op | LOCK_NB);
        if (rc == 0) {
            fputs("nav-not-blocked\n", stderr);
            fflush(stderr);
        } else if (errno == EWOULDBLOCK) {
            fputs("nav-blocked\n", stderr);
            fflush(stderr);
            rc = real(fd, op);
        } else {
            return -1;
        }
    } else {
        rc = real(fd, op);
    }
    if (rc == 0 && op == LOCK_EX && pause_path) {
        pauses++;
        if (pauses == env_count("BLT_TEST_NAV_FLOCK_PAUSE_COUNT"))
            (void)pause_here();
    }
    return rc;
}

int close(int fd) {
    static int (*real)(int);
    static int pauses;
    char path[PATH_MAX];
    const char *pause_at = getenv("BLT_TEST_NAV_CLOSE_PAUSE_AT");
    int pause_path = pause_at != NULL && fd_path(fd, path, sizeof(path))
        && strcmp(path, pause_at) == 0;
    int hit = 0;
    int rc;
    if (real == NULL)
        real = dlsym(RTLD_NEXT, "close");
    if (pause_path) {
        pauses++;
        hit = pauses == env_count("BLT_TEST_NAV_CLOSE_PAUSE_COUNT");
    }
    rc = real(fd);
    if (rc == 0 && hit)
        (void)pause_here();
    return rc;
}
