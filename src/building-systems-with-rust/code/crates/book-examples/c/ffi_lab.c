#include "ffi_lab.h"

#include <stdlib.h>
#include <string.h>

struct FfiCounter {
    uint64_t value;
};

uint32_t ffi_add_u32(uint32_t a, uint32_t b) {
    return a + b;
}

size_t ffi_cstr_len(const char *s) {
    if (s == NULL) {
        return 0;
    }
    return strlen(s);
}

FfiEvent ffi_make_event(uint32_t id, int32_t level, double latency_ms) {
    FfiEvent ev;
    ev.id = id;
    ev.level = level;
    ev.latency_ms = latency_ms;
    return ev;
}

size_t ffi_event_size(void) {
    return sizeof(FfiEvent);
}

size_t ffi_event_latency_offset(void) {
    return offsetof(FfiEvent, latency_ms);
}

char *ffi_alloc_greeting(const char *name) {
    const char *prefix = "hello, ";
    const char *safe_name = (name != NULL) ? name : "world";
    size_t prefix_len = strlen(prefix);
    size_t name_len = strlen(safe_name);
    char *buf = (char *)malloc(prefix_len + name_len + 1);
    if (buf == NULL) {
        return NULL;
    }
    memcpy(buf, prefix, prefix_len);
    memcpy(buf + prefix_len, safe_name, name_len);
    buf[prefix_len + name_len] = '\0';
    return buf;
}

void ffi_free_string(char *ptr) {
    free(ptr);
}

int ffi_visit_chunks(
    const uint8_t *data,
    size_t len,
    size_t chunk_size,
    FfiChunkCallback cb,
    void *user_data
) {
    if (cb == NULL || chunk_size == 0) {
        return -2;
    }
    if (len == 0) {
        return 0;
    }
    if (data == NULL) {
        return -2;
    }

    size_t offset = 0;
    while (offset < len) {
        size_t remaining = len - offset;
        size_t step = (remaining < chunk_size) ? remaining : chunk_size;
        int status = cb(data + offset, step, user_data);
        if (status != 0) {
            return status;
        }
        offset += step;
    }
    return 0;
}

FfiCounter *ffi_counter_new(uint64_t initial) {
    FfiCounter *counter = (FfiCounter *)malloc(sizeof(FfiCounter));
    if (counter == NULL) {
        return NULL;
    }
    counter->value = initial;
    return counter;
}

uint64_t ffi_counter_add(FfiCounter *counter, uint64_t delta) {
    if (counter == NULL) {
        return 0;
    }
    counter->value += delta;
    return counter->value;
}

uint64_t ffi_counter_value(const FfiCounter *counter) {
    if (counter == NULL) {
        return 0;
    }
    return counter->value;
}

void ffi_counter_free(FfiCounter *counter) {
    free(counter);
}
