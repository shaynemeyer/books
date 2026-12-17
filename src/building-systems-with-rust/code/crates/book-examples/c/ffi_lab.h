#ifndef FFI_LAB_H
#define FFI_LAB_H

#include <stddef.h>
#include <stdint.h>

typedef struct FfiEvent {
    uint32_t id;
    int32_t level;
    double latency_ms;
} FfiEvent;

typedef struct FfiCounter FfiCounter;

typedef int (*FfiChunkCallback)(
    const uint8_t *chunk,
    size_t len,
    void *user_data
);

uint32_t ffi_add_u32(uint32_t a, uint32_t b);
size_t ffi_cstr_len(const char *s);

FfiEvent ffi_make_event(uint32_t id, int32_t level, double latency_ms);
size_t ffi_event_size(void);
size_t ffi_event_latency_offset(void);

char *ffi_alloc_greeting(const char *name);
void ffi_free_string(char *ptr);

int ffi_visit_chunks(
    const uint8_t *data,
    size_t len,
    size_t chunk_size,
    FfiChunkCallback cb,
    void *user_data
);

FfiCounter *ffi_counter_new(uint64_t initial);
uint64_t ffi_counter_add(FfiCounter *counter, uint64_t delta);
uint64_t ffi_counter_value(const FfiCounter *counter);
void ffi_counter_free(FfiCounter *counter);

#endif
