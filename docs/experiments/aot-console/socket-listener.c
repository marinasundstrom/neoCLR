#include "socket-listener.h"
#ifdef NEOCLR_FILE_WATCH
#include "../../../tools/filewatch-provider/include/neoclr_filewatch.h"
#endif
#ifdef NEOCLR_HTTP_WORKERS
#include "../../../runtime/native/workers/http-workers.h"
#endif
#include "../../../runtime/native/memory/memory-views.h"
#ifdef NEOCLR_NATIVE_GC
#include "native-gc.h"
#endif
#include <stdatomic.h>
#include "../../../runtime/native/trace/session.h"
#ifdef NEOCLR_EXECUTION_TRACE
static _Atomic uint64_t next_trace_scope = 1;
#endif
#ifndef _WIN32
#include <poll.h>
#endif
#include <string.h>
#include <stdlib.h>

#ifdef NEOCLR_HTTPS_SERVER
#include "../https-server/native-tls.h"
/* Experimental HTTPS-only host capability. Ordinary Socket builds stay TCP. */
#ifdef _WIN32
static char *tls_environment_utf8(const wchar_t *name) {
    wchar_t *wide = NULL;
    if (_wdupenv_s(&wide, NULL, name) != 0 || !wide) return NULL;
    int bytes = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, -1, NULL, 0, NULL, NULL);
    char *utf8 = bytes > 0 ? malloc((size_t)bytes) : NULL;
    if (utf8 && WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, -1,
                                    utf8, bytes, NULL, NULL) != bytes) {
        free(utf8);
        utf8 = NULL;
    }
    free(wide);
    return utf8;
}
#endif
static void *tls_config_from_environment(void) {
#ifdef _WIN32
    /* Owned UTF-8 snapshots match the Rust ABI without ANSI code-page loss. */
    char *certificate = tls_environment_utf8(L"NEOCLR_HTTPS_CERTIFICATE");
    char *key = tls_environment_utf8(L"NEOCLR_HTTPS_PRIVATE_KEY");
    void *config = neoclr_tls_config_new(certificate, key);
    free(certificate);
    free(key);
    return config;
#else
    return neoclr_tls_config_new(getenv("NEOCLR_HTTPS_CERTIFICATE"), getenv("NEOCLR_HTTPS_PRIVATE_KEY"));
#endif
}
static int64_t tls_io(void *state, unsigned char *data, uint32_t count, int32_t sending) {
    neoclr_socket_descriptor fd = *(neoclr_socket_descriptor *)state;
    int64_t result = neoclr_os_transfer(fd, data, count, sending);
    if (result >= 0) return result;
    return result == -1 && neoclr_os_retry(neoclr_os_error()) ? -1 : -2;
}
static void tls_close(neoclr_socket_scope *scope, unsigned slot) {
    neoclr_tls_session_free(scope->slots[slot].tls, &scope->slots[slot].descriptor, tls_io);
    scope->slots[slot].tls = NULL;
}
#endif
static _Thread_local neoclr_socket_scope *head;
static _Atomic uint64_t next_id = 1;
#ifdef NEOCLR_NATIVE_GC
static void release_client(neoclr_socket_scope *, unsigned);
static void release_file_append(neoclr_socket_scope *, unsigned);
#ifndef NEOCLR_SHARED_READY_QUEUE
struct neoclr_runnable {
    struct neoclr_runnable *next;
    uint64_t callback, order;
};
#endif
static uint64_t runnable_order(neoclr_socket_scope *scope) {
#ifdef NEOCLR_SHARED_READY_QUEUE
    const neoclr_ready_item *item=neoclr_ready_first(&scope->runnable);
    return item?item->order:0;
#else
    return scope->runnable_head?scope->runnable_head->order:0;
#endif
}
static int take_runnable(neoclr_socket_scope *scope, uint64_t *callback) {
#ifdef NEOCLR_SHARED_READY_QUEUE
    neoclr_ready_item item;
    if (!neoclr_ready_pop(&scope->runnable,0,&item)) return 0;
    scope->runnable_delivery=item.identity;
    scope->prefer_runnable=0;
    *callback=item.identity;
#else
    neoclr_runnable *item = scope->runnable_head;
    if (!item) return 0;
    scope->runnable_head = item->next;
    if (!scope->runnable_head) scope->runnable_tail = NULL;
    scope->runnable_delivery = item->callback;
    scope->prefer_runnable = 0;
    *callback = item->callback;
    free(item);
#endif
    NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_DEQUEUE,
        scope->trace_identity, *callback, 0, 0);
    return 1;
}
#endif
#ifdef NEOCLR_NATIVE_GC
static void release_transfer(neoclr_socket_scope *scope, unsigned i) {
    if (scope->operations[i].buffer_root) {
        neoclr_gc_host_root_release_v1(scope->context, scope->operations[i].buffer_root);
        scope->operations[i].buffer_root = 0;
    }
    if (scope->operations[i].buffer) {
        free(scope->operations[i].buffer);
        scope->operations[i].buffer = NULL;
        scope->transfer_bytes -= scope->operations[i].count;
    }
}
static uint64_t monotonic_ns(void) {
    return neoclr_os_monotonic_ns();
}
static _Atomic uint64_t network_origin;
static uint64_t get_network_origin(uint64_t now) {
    uint64_t origin = atomic_load_explicit(&network_origin, memory_order_relaxed);
    if (!origin) {
        atomic_compare_exchange_strong_explicit(&network_origin, &origin, now,
            memory_order_relaxed, memory_order_relaxed);
        if (!origin) origin = now;
    }
    return origin;
}
static int32_t deadline_ns(int64_t stamp, uint64_t *output) {
    uint64_t now = monotonic_ns();
    if (stamp < 0 || !now) return 3;
    uint64_t origin = get_network_origin(now);
    if ((uint64_t)stamp > (UINT64_MAX - origin) / UINT64_C(1000000)) return 3;
    *output = origin + (uint64_t)stamp * UINT64_C(1000000);
    return 0;
}
int32_t neoclr_socket_deadline_after_v1(int32_t milliseconds, neoclr_aot_context *context, int64_t *output) {
    if (!context || !output || milliseconds < 1 || milliseconds > 60000) return 3;
    uint64_t now = monotonic_ns();
    if (!now) return 3;
    uint64_t origin = get_network_origin(now);
    now = monotonic_ns(); /* Origin may have been published by a later-sampling thread. */
    if (!now || now < origin) return 3;
    uint64_t elapsed = now - origin;
    *output = (int64_t)(elapsed / UINT64_C(1000000) + (elapsed % UINT64_C(1000000) != 0) + (uint64_t)milliseconds);
    return 0;
}
int32_t neoclr_socket_deadline_expired_v1(int64_t stamp, neoclr_aot_context *context, int32_t *output) {
    uint64_t deadline;
    if (!context || !output || deadline_ns(stamp, &deadline)) return 3;
    uint64_t now = monotonic_ns();
    if (!now) return 3;
    *output = now >= deadline;
    return 0;
}
#endif
static neoclr_socket_scope *find_scope(neoclr_aot_context *context) {
    for (neoclr_socket_scope *s = head; s; s = s->previous) if (s->context == context) return s;
    return NULL;
}
static int32_t publish(void *output, uint64_t tag, uint64_t value) {
    uint64_t lanes[2] = {tag, value};
    memcpy(output, lanes, sizeof(lanes));
    return 0;
}
#if (defined(__APPLE__) || defined(__linux__) || defined(_WIN32)) && defined(NEOCLR_NATIVE_GC)
#include "../../../runtime/native/storage/file-input.inc"
#endif
static uint64_t error_code(int error) {
    return neoclr_os_error_code(error);
}
int32_t neoclr_socket_scope_enter_v1(neoclr_socket_scope *scope, neoclr_aot_context *context) {
    if (!scope || !context || find_scope(context)) return 3;
    for (neoclr_socket_scope *s = head; s; s = s->previous) if (s == scope) return 3;
    if (neoclr_os_start()) return 3;
    memset(scope, 0, sizeof(*scope));
#ifdef NEOCLR_EXECUTION_TRACE
    scope->trace_identity = atomic_fetch_add(&next_trace_scope, 1);
    if (!scope->trace_identity || scope->trace_identity == UINT64_MAX) abort();
#endif
#ifdef NEOCLR_SHARED_READY_QUEUE
    neoclr_ready_init(&scope->runnable,scope->runnable_items,NEOCLR_GC_HOST_ROOT_LIMIT);
#endif
#ifdef NEOCLR_HTTPS_SERVER
    scope->tls_config = tls_config_from_environment();
    if (!scope->tls_config) { neoclr_os_stop(); return 3; }
#endif
    scope->context = context; scope->previous = head; head = scope;
    return 0;
}
int32_t neoclr_socket_scope_leave_v1(neoclr_socket_scope *scope) {
    if (!scope || scope != head) return 3;
#if (defined(__APPLE__) || defined(__linux__) || defined(_WIN32)) && defined(NEOCLR_NATIVE_GC)
    for (unsigned i = 0; i < 64; ++i)
        if (scope->input_files[i].id) input_file_release(scope->input_files[i].descriptor);
#endif
#ifdef NEOCLR_FILE_WATCH
    for (unsigned i = 0; i < 64; i++) {
        if (scope->file_watches[i]) neoclr_filewatch_close_v1(scope->file_watches[i]);
        scope->file_watches[i] = 0;
    }
#endif
    int32_t status = 0;
    for (unsigned i = 0; i < 64; i++) {
#ifdef NEOCLR_HTTPS_SERVER
        tls_close(scope, i);
#endif
        if (scope->slots[i].id && neoclr_os_close(scope->slots[i].descriptor)) status = 3;
        scope->slots[i].id = 0;
    }
#ifdef NEOCLR_NATIVE_GC
#ifdef NEOCLR_SHARED_READY_QUEUE
    neoclr_ready_item item;
    while (neoclr_ready_pop(&scope->runnable,0,&item)) {
        NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_ABANDON,
            scope->trace_identity, item.identity, 0, 0);
        if (neoclr_gc_host_root_release_v1(scope->context,item.identity)) status=3;
    }
#else
    while (scope->runnable_head) {
        neoclr_runnable *item = scope->runnable_head;
        scope->runnable_head = item->next;
        NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_ABANDON,
            scope->trace_identity, item->callback, 0, 0);
        if (neoclr_gc_host_root_release_v1(scope->context, item->callback)) status = 3;
        free(item);
    }
    scope->runnable_tail = NULL;
#endif
    if (scope->runnable_delivery && neoclr_gc_host_root_release_v1(scope->context, scope->runnable_delivery)) status = 3;
    scope->runnable_delivery = 0;
    if (scope->timer_delivery && neoclr_gc_host_root_release_v1(scope->context, scope->timer_delivery)) status = 3;
    scope->timer_delivery = 0;
    if (scope->scheduler_delivery && neoclr_gc_host_root_release_v1(scope->context, scope->scheduler_delivery)) status = 3;
    scope->scheduler_delivery = 0;
    scope->scheduler_boundary = NULL;
    for (unsigned i = 0; i < 64; i++) {
        if (scope->operations[i].callback && neoclr_gc_host_root_release_v1(scope->context, scope->operations[i].callback)) status = 3;
        release_client(scope, i);
        release_file_append(scope, i);
        release_transfer(scope, i);
        memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
    }
#endif
#ifdef NEOCLR_HTTPS_SERVER
    neoclr_tls_config_free(scope->tls_config);
    scope->tls_config = NULL;
#endif
    if (neoclr_os_stop()) status = 3;
    head = scope->previous;
    scope->context = NULL; scope->previous = NULL;
    return status;
}
int32_t neoclr_socket_listen_v1(const neoclr_aot_text *address, int32_t port, int32_t backlog,
                              neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !address || !output) return 3;
    /* Strict dotted decimal, including rejection of leading zeros: match Rust
     * Ipv4Addr parsing rather than accepting inet_aton's shorthand/octal forms. */
    if (!address->length || address->length > 15) return publish(output, 2, 6);
    const unsigned char *text = (const void *)(address + 1);
    unsigned octets[4], part = 0, value = 0, digits = 0;
    for (uint64_t i = 0; i <= address->length; i++) {
        unsigned c = i == address->length ? '.' : text[i];
        if (c == '.') {
            if (!digits || part == 4) return publish(output, 2, 6);
            octets[part++] = value; value = 0; digits = 0;
        } else {
            if (c < '0' || c > '9' || (digits && !value) || digits == 3) return publish(output, 2, 6);
            value = value * 10 + c - '0'; digits++;
            if (value > 255) return publish(output, 2, 6);
        }
    }
    if (part != 4) return publish(output, 2, 6);
    if (port < 0 || port > 65535 || backlog < 1 || backlog > 128) return publish(output, 2, 3);
    unsigned slot = 0;
    while (slot < 64 && scope->slots[slot].id) slot++;
    if (slot == 64) return publish(output, 2, 4);
    uint64_t id = atomic_load_explicit(&next_id, memory_order_relaxed);
    do {
        if (id >= INT64_MAX) return publish(output, 2, 4);
    } while (!atomic_compare_exchange_weak_explicit(&next_id, &id, id + 1, memory_order_relaxed, memory_order_relaxed));
#ifdef NEOCLR_HTTP_WORKERS
    int shared_descriptor = -1;
    int shared = neoclr_http_workers_listener((octets[0] << 24) | (octets[1] << 16) | (octets[2] << 8) | octets[3], port, backlog, &shared_descriptor);
    if (shared < 0) return publish(output, 2, error_code(neoclr_os_error()));
    if (shared) {
        scope->slots[slot].id = id; scope->slots[slot].descriptor = shared_descriptor; scope->slots[slot].listener = 1;
        return publish(output, 5, id);
    }
#endif
    neoclr_socket_descriptor descriptor = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (descriptor == NEOCLR_INVALID_SOCKET) return publish(output, 2, error_code(neoclr_os_error()));
    struct sockaddr_in endpoint = {0};
    endpoint.sin_family = AF_INET; endpoint.sin_port = htons((uint16_t)port);
    endpoint.sin_addr.s_addr = htonl((octets[0] << 24) | (octets[1] << 16) | (octets[2] << 8) | octets[3]);
    if (neoclr_os_configure(descriptor) ||
        bind(descriptor, (const struct sockaddr *)&endpoint, sizeof(endpoint)) || listen(descriptor, backlog)) {
        int error = neoclr_os_error();
        neoclr_os_close(descriptor);
        return publish(output, 2, error_code(error));
    }
    scope->slots[slot].id = id; scope->slots[slot].descriptor = descriptor; scope->slots[slot].listener = 1;
    return publish(output, 5, id);
}
int32_t neoclr_socket_local_port_v1(uint64_t handle, neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (handle && scope->slots[i].id == handle) {
        struct sockaddr_in endpoint;
        neoclr_socklen length = sizeof(endpoint);
        if (getsockname(scope->slots[i].descriptor, (struct sockaddr *)&endpoint, &length)) return publish(output, 2, error_code(neoclr_os_error()));
        return publish(output, 1, ntohs(endpoint.sin_port));
    }
    return publish(output, 2, 1);
}
int32_t neoclr_socket_close_v1(uint64_t handle, neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (handle && scope->slots[i].id == handle) {
        /* Match interpreter idempotence; release identity before closing, and never
         * retry close on EINTR where descriptor reuse could close another resource. */
        scope->slots[i].id = 0;
#ifdef NEOCLR_NATIVE_GC
        for (unsigned op = 0; op < 64; op++) {
            if (scope->operations[op].state == 1 && scope->operations[op].listener == handle) {
                scope->operations[op].state = 2;
                scope->operations[op].tag = 2; scope->operations[op].value = 1;
                release_transfer(scope, op);
            }
        }
#endif
#ifdef NEOCLR_HTTPS_SERVER
        tls_close(scope, i);
#endif
        neoclr_os_close(scope->slots[i].descriptor);
        break;
    }
    return publish(output, 0, 0);
}

#ifdef NEOCLR_NATIVE_GC
static uint64_t new_operation_id(void) {
    uint64_t id = atomic_load_explicit(&next_id, memory_order_relaxed);
    do { if (id >= INT64_MAX) return 0; }
    while (!atomic_compare_exchange_weak_explicit(&next_id, &id, id + 1,
                memory_order_relaxed, memory_order_relaxed));
    return id;
}
#include "socket-client-internal.h"
#include "file-append-internal.h"
/* One-shot timer roots remain valid until the next owner-thread poll. The host
 * must install/invoke each returned callback before polling again. */
static int32_t timer_start(int32_t milliseconds, void *callback,
    neoclr_aot_context *context, int64_t *output, int optional) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !callback || !output || milliseconds < 0) return 3;
    unsigned slot = 0;
    while (slot < 64 && scope->operations[slot].state) slot++;
    if (slot == 64) {
        if (!optional) return 3;
        *output = 0;
        return 0;
    }
    uint64_t now = monotonic_ns(), delay = (uint64_t)milliseconds * UINT64_C(1000000);
    if (!now || now > UINT64_MAX - delay) return 3;
    uint64_t id = new_operation_id(), root = 0;
    if (!id) return 3;
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) return status;
    scope->operations[slot].id = id;
    scope->operations[slot].callback = root;
    scope->operations[slot].deadline = now + delay;
    scope->operations[slot].kind = 6;
    scope->operations[slot].state = 1;
    *output = (int64_t)id;
    return 0;
}
int32_t neoclr_timer_start_v1(int32_t milliseconds, void *callback,
    neoclr_aot_context *context, int64_t *output) {
    return timer_start(milliseconds, callback, context, output, 0);
}
int32_t neoclr_timer_try_start_v1(int32_t milliseconds, void *callback,
    neoclr_aot_context *context, int64_t *output) {
    return timer_start(milliseconds, callback, context, output, 1);
}
int32_t neoclr_timer_cancel_v1(uint64_t id, neoclr_aot_context *context, int32_t *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) {
        if (!id || scope->operations[i].id != id || scope->operations[i].kind != 6) continue;
        if (scope->operations[i].state == 1 || scope->operations[i].state == 2) {
            if (neoclr_gc_host_root_release_v1(context, scope->operations[i].callback)) return 3;
            memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
            *output = 1;
            return 0;
        }
    }
    *output = 0;
    return 0;
}
int32_t neoclr_socket_accept_v1(uint64_t listener, void *callback,
                               neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output || !callback) return 3;
    unsigned socket = 0, operation = 0, resources = 0;
    while (socket < 64 && scope->slots[socket].id != listener) socket++;
    if (!listener || socket == 64) return publish(output, 2, 1);
    if (!scope->slots[socket].listener) return publish(output, 2, 12);
    for (unsigned i = 0; i < 64; i++) {
        resources += scope->slots[i].id != 0;
        resources += scope->operations[i].state == 1 && (scope->operations[i].kind == 1 || scope->operations[i].kind == 4);
        if (scope->operations[i].state == 1 && scope->operations[i].kind == 1 && scope->operations[i].listener == listener)
            return publish(output, 2, 2);
    }
    while (operation < 64 && scope->operations[operation].state) operation++;
    if (operation == 64 || resources >= 64) return publish(output, 2, 14);
    uint64_t id = new_operation_id(), root;
    if (!id) return publish(output, 2, 4);
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) return status;
    scope->operations[operation].id = id;
    scope->operations[operation].listener = listener;
    scope->operations[operation].callback = root;
    scope->operations[operation].state = 1;
    scope->operations[operation].kind = 1;
    return publish(output, 5, id);
}
/* One nonconsuming read-closure observer per connection; shares bounded rooted
 * operation admission but does not occupy the receive lane or retain a buffer. */
int32_t neoclr_socket_wait_read_closure_v1(uint64_t socket, void *callback,
    neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output || !callback) return 3;
    unsigned slot = 0, operation = 0;
    while (slot < 64 && scope->slots[slot].id != socket) slot++;
    if (!socket || slot == 64) return publish(output, 2, 1);
    if (scope->slots[slot].listener) return publish(output, 2, 12);
    for (unsigned i = 0; i < 64; i++)
        if (scope->operations[i].state == 1 && scope->operations[i].kind == 9 && scope->operations[i].listener == socket)
            return publish(output, 2, 2);
    while (operation < 64 && scope->operations[operation].state) operation++;
    if (operation == 64) return publish(output, 2, 4);
    uint64_t id = new_operation_id(), root = 0;
    if (!id) return publish(output, 2, 4);
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) return status;
    scope->operations[operation].id = id;
    scope->operations[operation].listener = socket;
    scope->operations[operation].callback = root;
    scope->operations[operation].state = 1;
    scope->operations[operation].kind = 9;
    return publish(output, 5, id);
}

int32_t neoclr_socket_cancel_v1(uint64_t operation, neoclr_aot_context *context, int32_t *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (operation && scope->operations[i].id == operation) {
        if (scope->operations[i].kind >= 5 && scope->operations[i].kind != 9) return 3;
        *output = scope->operations[i].state == 1;
        if (*output) {
            scope->operations[i].state = 2;
            scope->operations[i].tag = 2; scope->operations[i].value = 5;
#ifdef NEOCLR_HTTPS_SERVER
            for (unsigned slot = 0; slot < 64; slot++)
                if (scope->operations[i].kind != 9 && scope->slots[slot].id == scope->operations[i].listener)
                    neoclr_tls_abort(scope->slots[slot].tls);
#endif
            release_client(scope, i);
            release_transfer(scope, i);
        }
        return 0;
    }
    return 3;
}
static int32_t take_result(uint64_t operation, neoclr_aot_context *context, void *output, int accept_result) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (operation && scope->operations[i].id == operation) {
        if (scope->operations[i].state != 3 || ((scope->operations[i].kind == 1 || scope->operations[i].kind == 4) != accept_result) || (scope->operations[i].kind >= 5 && scope->operations[i].kind != 9)) return 3;
        if (neoclr_gc_host_root_release_v1(context, scope->operations[i].callback)) return 3;
        publish(output, scope->operations[i].tag, scope->operations[i].value);
        release_client(scope, i);
        release_file_append(scope, i);
        release_transfer(scope, i);
        memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
        return 0;
    }
    return 3;
}
int32_t neoclr_socket_connect_result_v1(uint64_t operation, neoclr_aot_context *context, void *output) {
    return take_result(operation, context, output, 1);
}
int32_t neoclr_socket_transfer_result_v1(uint64_t operation, neoclr_aot_context *context, void *output) {
    return take_result(operation, context, output, 0);
}
static int32_t transfer(int memory, int sending, uint64_t until, uint64_t socket, void *array, int32_t offset, int32_t count,
    void *callback, neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || (!array && !memory) || !callback || !output) return 3;
    unsigned slot = 0, op = 0;
    while (slot < 64 && scope->slots[slot].id != socket) slot++;
    if (!socket || slot == 64) return publish(output, 2, 1);
    if (scope->slots[slot].listener) return publish(output, 2, 12);
    unsigned kind = sending ? 3 : 2;
    for (unsigned i = 0; i < 64; i++)
        if (scope->operations[i].state == 1 && scope->operations[i].kind == kind && scope->operations[i].listener == socket)
            return publish(output, 2, 2);
    neoclr_byte_view view = {0};
    if (memory) {
        int32_t status = neoclr_byte_view_create_v1(context, array, offset, count,
            sending ? NEOCLR_VIEW_READONLY_MEMORY : NEOCLR_VIEW_MEMORY, &view);
        if (status) return status;
        if (count > 65536) return publish(output, 2, 4);
    } else {
        /* Legacy bootstrap array contract. */
        uint64_t header, length;
        memcpy(&header, array, 8); memcpy(&length, (unsigned char *)array + 8, 8);
        if ((header != UINT64_C(0x80000001) && header != UINT64_C(0x80000002)) || length > 65536) return 3;
        if (offset < 0 || count < 0 || (uint64_t)offset > length || (uint64_t)count > length - (uint64_t)offset)
            return publish(output, 2, 3);
    }
    while (op < 64 && scope->operations[op].state) op++;
    if (op == 64 || (uint64_t)count > UINT64_C(262144) - scope->transfer_bytes) return publish(output, 2, 4);
    uint64_t now = monotonic_ns(), id = new_operation_id(), root = 0, destination = 0;
    if (!now) return 3;
    if (until && now >= until) return publish(output, 2, 10);
    if (memory) {
        neoclr_byte_access access;
        int32_t status = neoclr_byte_view_access_v1(context, &view, !sending, &access);
        if (status) return status;
    } else if (sending && neoclr_check_bytes_initialized_v1(array, offset, count)) return 3;
    if (!id) return publish(output, 2, 4);
    unsigned char *copy = count ? malloc((size_t)count) : NULL;
    if (count && !copy) return publish(output, 2, 4);
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (!status && !sending && array) status = neoclr_gc_host_root_create_v1(context, array, &destination);
    if (status) {
        if (root) neoclr_gc_host_root_release_v1(context, root);
        free(copy); return status;
    }
    if (sending && count) memcpy(copy, (unsigned char *)array + 16 + offset, (size_t)count);
    scope->operations[op].id = id; scope->operations[op].listener = socket;
    scope->operations[op].callback = root; scope->operations[op].buffer_root = destination;
    scope->operations[op].state = 1; scope->operations[op].kind = kind;
    scope->operations[op].offset = (uint32_t)offset; scope->operations[op].count = (uint32_t)count;
    scope->operations[op].buffer = copy; scope->operations[op].deadline = now + UINT64_C(5000000000);
    if (until && until < scope->operations[op].deadline) scope->operations[op].deadline = until;
    scope->transfer_bytes += (uint64_t)count;
    return publish(output, 5, id);
}
int32_t neoclr_socket_receive_v1(uint64_t socket, void *array, int32_t offset, int32_t count,
    void *callback, neoclr_aot_context *context, void *output) {
    return transfer(0, 0, 0, socket, array, offset, count, callback, context, output);
}
int32_t neoclr_socket_send_v1(uint64_t socket, void *array, int32_t offset, int32_t count,
    void *callback, neoclr_aot_context *context, void *output) {
    return transfer(0, 1, 0, socket, array, offset, count, callback, context, output);
}
int32_t neoclr_socket_receive_until_v1(uint64_t socket, void *array, int32_t offset, int32_t count,
    int64_t stamp, void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline;
    if (deadline_ns(stamp, &deadline)) return 3;
    return transfer(0, 0, deadline, socket, array, offset, count, callback, context, output);
}
int32_t neoclr_socket_send_until_v1(uint64_t socket, void *array, int32_t offset, int32_t count,
    int64_t stamp, void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline;
    if (deadline_ns(stamp, &deadline)) return 3;
    return transfer(0, 1, deadline, socket, array, offset, count, callback, context, output);
}
int32_t neoclr_socket_receive_memory_v1(uint64_t socket, void *owner, int32_t offset, int32_t count,
    void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline = 0;
    return transfer(1, 0, deadline, socket, owner, offset, count, callback, context, output);
}
int32_t neoclr_socket_receive_until_memory_v1(uint64_t socket, void *owner, int32_t offset, int32_t count,
    int64_t stamp, void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline;
    if (deadline_ns(stamp, &deadline)) return 3;
    return transfer(1, 0, deadline, socket, owner, offset, count, callback, context, output);
}
int32_t neoclr_socket_send_memory_v1(uint64_t socket, void *owner, int32_t offset, int32_t count,
    void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline = 0;
    return transfer(1, 1, deadline, socket, owner, offset, count, callback, context, output);
}
int32_t neoclr_socket_send_until_memory_v1(uint64_t socket, void *owner, int32_t offset, int32_t count,
    int64_t stamp, void *callback, neoclr_aot_context *context, void *output) {
    uint64_t deadline;
    if (deadline_ns(stamp, &deadline)) return 3;
    return transfer(1, 1, deadline, socket, owner, offset, count, callback, context, output);
}
/* Owner-thread wait only: no completion, root transfer, collection or guest call.
 * Readiness is a hint; the ordinary poll remains the authority for outcomes. */
#ifdef NEOCLR_WORKER_DELIVERY
#ifdef _WIN32
#error Worker delivery currently requires POSIX descriptors
#endif
void neoclr_scheduler_wait_v1(neoclr_aot_context *context) {
    neoclr_scheduler_wait_external_v1(context, -1);
}
void neoclr_scheduler_wait_external_v1(neoclr_aot_context *context, int external) {
#else
void neoclr_scheduler_wait_v1(neoclr_aot_context *context) {
#endif
#if !defined(NEOCLR_SCHEDULER_LEGACY_WAIT)
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || context->fault.code || scope->scheduler_delivery || runnable_order(scope)) return;
#ifdef _WIN32
    fd_set reads, writes, errors;
    FD_ZERO(&reads); FD_ZERO(&writes); FD_ZERO(&errors);
#else
    /* poll also handles descriptors above FD_SETSIZE; the operation table, not
     * the descriptor number, bounds this array. Readiness never consumes I/O. */
#ifdef NEOCLR_WORKER_DELIVERY
    struct pollfd descriptors[65];
#else
    struct pollfd descriptors[64];
#endif
#endif
    uint64_t now = monotonic_ns(), delay = UINT64_C(1000000);
    if (!now) { neoclr_os_pause(); return; }
    unsigned watched = 0;
    for (unsigned i = 0; i < 64; i++) {
        uint32_t state = scope->operations[i].state, kind = scope->operations[i].kind;
        if (state == 2) return;
        if (state != 1 || kind == 8) continue;
        if (kind >= 2 && kind <= 6) {
            uint64_t deadline = scope->operations[i].deadline;
            if (deadline <= now) return;
            if (deadline - now < delay) delay = deadline - now;
        }
        neoclr_socket_descriptor fd = NEOCLR_INVALID_SOCKET;
        if (kind >= 1 && kind <= 3) {
            unsigned slot = 0;
            while (slot < 64 && scope->slots[slot].id != scope->operations[i].listener) slot++;
            if (slot == 64) return; /* Let poll report the broken operation. */
#ifdef NEOCLR_HTTPS_SERVER
            /* Legacy native TLS does not expose its desired I/O direction yet. */
            if (scope->slots[slot].tls) continue;
#endif
            fd = scope->slots[slot].descriptor;
        } else if (kind == 4) fd = scope->operations[i].connecting;
        if (fd == NEOCLR_INVALID_SOCKET) continue;
#ifdef _WIN32
        if (kind <= 2) FD_SET(fd, &reads);
        else FD_SET(fd, &writes);
        if (kind == 4) FD_SET(fd, &errors);
#else
        descriptors[watched] = (struct pollfd){fd, kind <= 2 ? POLLIN : POLLOUT, 0};
#endif
        watched++;
    }
#ifdef NEOCLR_WORKER_DELIVERY
    if (external >= 0) descriptors[watched++] = (struct pollfd){external, POLLIN, 0};
#endif
    if (!watched) { neoclr_os_pause(); return; }
    /* At most 64 pending operations, matching Winsock's default fd_set capacity.
     * Keep the existing 1 ms poll cap for DNS, timers and legacy TLS, which do not
     * yet have a shared wakeup event. OS scheduling can exceed this requested cap. */
#ifdef _WIN32
    struct timeval timeout = {0, (long)((delay + 999) / 1000)};
    int result = select(0, reads.fd_count ? &reads : NULL,
        writes.fd_count ? &writes : NULL, errors.fd_count ? &errors : NULL, &timeout);
    if (result == SOCKET_ERROR) neoclr_os_pause(); /* Avoid spinning on provider errors. */
#else
    int result = poll(descriptors, watched, (int)((delay + 999999) / 1000000));
    /* EINTR/readiness/errors are hints for the authoritative next scheduler poll.
     * A provider failure must not turn the owner loop into a busy spin. */
    if (result < 0 && errno != EINTR) neoclr_os_pause();
#endif
#else
    (void)context;
#ifdef NEOCLR_WORKER_DELIVERY
    (void)external;
#endif
    neoclr_os_pause();
#endif
}

static int32_t socket_poll(neoclr_aot_context *, uint64_t *);
int32_t neoclr_socket_poll_v1(neoclr_aot_context *context, uint64_t *callback) {
    for (const neoclr_probe_frame *f = neoclr_root_probe_head_v1(); f; f = f->previous)
        if (f->context == context) return -3;
    return socket_poll(context, callback);
}
int32_t neoclr_socket_poll_suspended_v1(neoclr_aot_context *context, uint64_t *callback,
    const neoclr_probe_frame *boundary) {
    if (!boundary || neoclr_root_probe_head_v1() != boundary || boundary->context != context) return -3;
    return socket_poll(context, callback);
}
int32_t neoclr_scheduler_step_v1(neoclr_aot_context *context, uint64_t *callback,
    const neoclr_probe_frame *boundary) {
    int32_t ready = boundary
        ? neoclr_socket_poll_suspended_v1(context, callback, boundary)
        : neoclr_socket_poll_v1(context, callback);
    if (ready) return ready;
    /* Poll first, even when the operation table is empty: the previous timer
     * delivery remains rooted until this owner advances or tears down the scope. */
    neoclr_socket_scope *scope = find_scope(context);
    for (unsigned i = 0; i < 64; i++)
        if (scope->operations[i].state && scope->operations[i].kind != 8) return NEOCLR_SCHEDULER_PENDING;
    return NEOCLR_SCHEDULER_IDLE;
}

static _Atomic uint64_t next_scheduler_destination = 1;
static int scheduler_boundary_valid(neoclr_aot_context *context, const neoclr_probe_frame *boundary) {
    if (boundary) return neoclr_root_probe_head_v1() == boundary && boundary->context == context;
    for (const neoclr_probe_frame *frame = neoclr_root_probe_head_v1(); frame; frame = frame->previous)
        if (frame->context == context) return 0;
    return 1;
}
int32_t neoclr_scheduler_capture_v1(neoclr_aot_context *context, int64_t *output,
    const neoclr_probe_frame *boundary) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output || !scheduler_boundary_valid(context, boundary)) return 3;
    if (!scope->scheduler_destination) {
        uint64_t next = atomic_load_explicit(&next_scheduler_destination, memory_order_relaxed);
        do {
            if (next >= INT64_MAX) return 3;
        } while (!atomic_compare_exchange_weak_explicit(&next_scheduler_destination, &next, next + 1,
            memory_order_relaxed, memory_order_relaxed));
        scope->scheduler_destination = next;
    }
    *output = (int64_t)scope->scheduler_destination;
    return 0;
}
int32_t neoclr_scheduler_submit_to_v1(neoclr_aot_context *context, int64_t destination,
    uint64_t callback, const neoclr_probe_frame *boundary) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || destination <= 0 || scope->scheduler_destination != (uint64_t)destination) return 3;
    return neoclr_scheduler_submit_v1(context, callback, boundary);
}
int32_t neoclr_scheduler_capture_managed_v1(neoclr_aot_context *context, int64_t *output) {
    const neoclr_probe_frame *boundary = neoclr_root_probe_head_v1();
    if (!boundary) return 3;
    return neoclr_scheduler_capture_v1(context, output, boundary);
}
int32_t neoclr_scheduler_submit_to_managed_v1(int64_t destination, void *callback,
    neoclr_aot_context *context, int32_t *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || destination <= 0 || scope->scheduler_destination != (uint64_t)destination) return 3;
    return neoclr_scheduler_submit_managed_v1(callback, context, output);
}

int32_t neoclr_scheduler_register_managed_v1(int64_t destination, void *callback,
    neoclr_aot_context *context, int64_t *output) {
    neoclr_socket_scope *scope = find_scope(context);
    const neoclr_probe_frame *boundary = neoclr_root_probe_head_v1();
    if (!scope || !output || !boundary || !scheduler_boundary_valid(context, boundary) ||
        destination <= 0 || scope->scheduler_destination != (uint64_t)destination) return 3;
    unsigned slot = 0;
    while (slot < 64 && scope->operations[slot].state) slot++;
    if (slot == 64) return NEOCLR_AOT_FAULT_NATIVE_MEMORY_LIMIT;
    uint64_t id = new_operation_id(), root = 0;
    if (!id) return 3;
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) return status;
    void *verified = NULL;
    status = neoclr_gc_callback_read_suspended_v1(context, root, &verified, boundary);
    if (status) { neoclr_gc_host_root_release_v1(context, root); return status; }
    scope->operations[slot].id = id;
    scope->operations[slot].callback = root;
    scope->operations[slot].kind = 8;
    scope->operations[slot].state = 1;
    *output = (int64_t)id;
    return 0;
}
static int32_t scheduler_registration_transition(int64_t registration, neoclr_aot_context *context,
    int32_t *output, int activate) {
    neoclr_socket_scope *scope = find_scope(context);
    const neoclr_probe_frame *boundary = neoclr_root_probe_head_v1();
    if (!scope || !output || !boundary || !scheduler_boundary_valid(context, boundary)) return 3;
    for (unsigned i = 0; i < 64; i++) {
        if (registration <= 0 || scope->operations[i].id != (uint64_t)registration ||
            scope->operations[i].kind != 8 || scope->operations[i].state != 1) continue;
        if (activate) {
            uint64_t order = new_operation_id();
            if (!order) return 3;
            scope->operations[i].id = order;
            scope->operations[i].kind = 7;
            scope->operations[i].state = 2;
        } else {
            int32_t status = neoclr_gc_host_root_release_v1(context, scope->operations[i].callback);
            if (status) return status;
            memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
        }
        *output = 1;
        return 0;
    }
    *output = 0;
    return 0;
}
int32_t neoclr_scheduler_activate_managed_v1(int64_t registration, neoclr_aot_context *context, int32_t *output) {
    return scheduler_registration_transition(registration, context, output, 1);
}
int32_t neoclr_scheduler_cancel_managed_v1(int64_t registration, neoclr_aot_context *context, int32_t *output) {
    return scheduler_registration_transition(registration, context, output, 0);
}

int32_t neoclr_scheduler_submit_v1(neoclr_aot_context *context, uint64_t callback,
    const neoclr_probe_frame *boundary) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope) return 3;
    void *value = NULL;
    int32_t status = boundary
        ? neoclr_gc_callback_read_suspended_v1(context, callback, &value, boundary)
        : neoclr_gc_callback_read_v1(context, callback, &value);
    if (status) return status;
    uint64_t order = new_operation_id();
    if (!order) return 3;
#ifdef NEOCLR_SHARED_READY_QUEUE
    if (scope->runnable.count==scope->runnable.capacity) return NEOCLR_AOT_FAULT_NATIVE_MEMORY_LIMIT;
    uint64_t root=0;
    status=neoclr_gc_host_root_create_v1(context,value,&root);
    if (status) return status;
    if (!neoclr_ready_push(&scope->runnable,(neoclr_ready_item){root,order})) abort();
#else
    neoclr_runnable *item = malloc(sizeof(*item));
    if (!item) return NEOCLR_AOT_FAULT_NATIVE_MEMORY_LIMIT;
    uint64_t root = 0;
    status = neoclr_gc_host_root_create_v1(context, value, &root);
    if (status) { free(item); return status; }
    *item = (neoclr_runnable){.next = NULL, .callback = root, .order = order};
    if (scope->runnable_tail) scope->runnable_tail->next = item;
    else scope->runnable_head = item;
    scope->runnable_tail = item;
#endif
    NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_ADMIT,
        scope->trace_identity, root, order, 0);
    return 0;
}

int32_t neoclr_scheduler_submit_managed_v1(void *callback, neoclr_aot_context *context, int32_t *output) {
    const neoclr_probe_frame *boundary = neoclr_root_probe_head_v1();
    if (!output || !boundary || boundary->context != context) return 3;
    uint64_t root = 0;
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) return status;
    status = neoclr_scheduler_submit_v1(context, root, boundary);
    if (neoclr_gc_host_root_release_v1(context, root)) return 3;
    if (!status) *output = 0;
    return status;
}

// Task.Run has a unit result; never write an Int32 into its result storage.
int32_t neoclr_schedule_task_managed_v1(void *callback, neoclr_aot_context *context, void *output) {
    (void)output;
    int32_t admitted = -1;
    return neoclr_scheduler_submit_managed_v1(callback, context, &admitted);
}

int32_t neoclr_scheduler_acquire_v1(neoclr_aot_context *context, uint64_t *delivery,
    const neoclr_probe_frame *boundary) {
#ifdef NEOCLR_HTTP_WORKERS
    if (neoclr_http_workers_stopping()) return -1;
#endif
    if (!delivery) return -3;
    uint64_t source = 0, owned = 0;
    int32_t progress = neoclr_scheduler_step_v1(context, &source, boundary);
    if (progress != NEOCLR_SCHEDULER_READY) {
        /* No unrooted delivery is in flight. Collect before the host waits or
         * exits its drain, retaining pending operation handles and parked stacks.
         * Invalid calls must neither collect nor change the caller's ticket. */
        if ((progress == NEOCLR_SCHEDULER_IDLE || progress == NEOCLR_SCHEDULER_PENDING) &&
            neoclr_gc_idle_v1(context, boundary)) return -3;
        return progress;
    }
    neoclr_socket_scope *scope = find_scope(context);
    if (scope->runnable_delivery == source) {
        // Runnable work has no independently consumable source result. Transfer
        // its root into the dispatch ticket; do not allocate another root when
        // the shared host-root budget may be full.
        owned = source;
        scope->runnable_delivery = 0;
    } else {
        void *callback = NULL;
        if (neoclr_gc_host_root_read_v1(context, source, &callback) ||
            neoclr_gc_host_root_create_v1(context, callback, &owned)) return -3;
    }
    scope->scheduler_delivery = owned;
    scope->scheduler_boundary = boundary;
    *delivery = owned;
    NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_DISPATCH,
        scope->trace_identity, source, owned, 0);
    return NEOCLR_SCHEDULER_READY;
}
int32_t neoclr_scheduler_complete_v1(neoclr_aot_context *context, uint64_t delivery,
    const neoclr_probe_frame *boundary) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !delivery || scope->scheduler_delivery != delivery ||
        scope->scheduler_boundary != boundary) return 3;
    if (boundary) {
        if (neoclr_root_probe_head_v1() != boundary || boundary->context != context) return 3;
    } else {
        for (const neoclr_probe_frame *f = neoclr_root_probe_head_v1(); f; f = f->previous)
            if (f->context == context) return 3;
    }
    if (neoclr_gc_host_root_release_v1(context, delivery)) return 3;
    NEOCLR_TRACE(NEOCLR_TRACE_SCHEDULER, NEOCLR_TRACE_SCHEDULE_RELEASE,
        scope->trace_identity, delivery, 0, 0);
    scope->scheduler_delivery = 0;
    scope->scheduler_boundary = NULL;
    return 0;
}

static int32_t socket_poll(neoclr_aot_context *context, uint64_t *callback) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !callback || context->fault.code || scope->scheduler_delivery) return -3;
    if (scope->runnable_delivery) {
        if (neoclr_gc_host_root_release_v1(context, scope->runnable_delivery)) return -3;
        scope->runnable_delivery = 0;
    }
    if (scope->timer_delivery) {
        if (neoclr_gc_host_root_release_v1(context, scope->timer_delivery)) return -3;
        scope->timer_delivery = 0;
    }
    // Reused table slots must not let a newly resubmitted batch overtake older
    // runnable work. Source arbitration still follows the rotating poll cursor.
    unsigned first_submission = 64;
    for (unsigned i = 0; i < 64; i++) {
        if (scope->operations[i].kind == 7 && scope->operations[i].state == 2 &&
            (first_submission == 64 || scope->operations[i].id < scope->operations[first_submission].id))
            first_submission = i;
    }
    uint64_t queued_order=runnable_order(scope);
    int queued_first = queued_order && (first_submission == 64 ||
        queued_order < scope->operations[first_submission].id);
    if (queued_first && scope->prefer_runnable) return take_runnable(scope, callback);
    unsigned first_timer = 64;
    uint64_t now = monotonic_ns();
    if (!now) return -3;
    for (unsigned i = 0; i < 64; i++) {
        if (scope->operations[i].kind != 6) continue;
        if (scope->operations[i].state && scope->operations[i].deadline <= now &&
            (first_timer == 64 || scope->operations[i].deadline < scope->operations[first_timer].deadline ||
             (scope->operations[i].deadline == scope->operations[first_timer].deadline &&
              scope->operations[i].id < scope->operations[first_timer].id))) {
            first_timer = i;
        }
    }
    for (unsigned n = 0; n < 64; n++) {
        unsigned i = (scope->poll_cursor + n) % 64;
        if (i == first_timer) scope->operations[i].state = 2;
        if (scope->operations[i].state == 1 && (scope->operations[i].kind == 4 || scope->operations[i].kind == 5)) {
            if (poll_client(scope, i)) return -3;
        }
        if (scope->operations[i].state == 1 && scope->operations[i].kind == 10) {
            int32_t result;
            if (neoclr_file_work_poll(scope->operations[i].file, &result)) {
                scope->operations[i].tag = 2; scope->operations[i].value = (uint64_t)result;
                scope->operations[i].state = 2;
            }
        }
        if (scope->operations[i].state == 1 && scope->operations[i].kind == 9) {
            unsigned slot = 0;
            while (slot < 64 && scope->slots[slot].id != scope->operations[i].listener) slot++;
            if (slot == 64) return -3;
            char byte;
            int64_t observed = recv(scope->slots[slot].descriptor, &byte, 1, MSG_PEEK);
            if (observed > 0 || (observed < 0 && neoclr_os_retry(neoclr_os_error()))) continue;
            scope->operations[i].tag = observed == 0 ? 1 : 2;
            scope->operations[i].value = observed == 0 ? 0 : error_code(neoclr_os_error());
            scope->operations[i].state = 2;
        }
        if (scope->operations[i].state == 1 && (scope->operations[i].kind == 2 || scope->operations[i].kind == 3)) {
            unsigned slot = 0;
            while (slot < 64 && scope->slots[slot].id != scope->operations[i].listener) slot++;
            if (slot == 64) return -3;
            uint64_t transfer_now = monotonic_ns();
            if (!transfer_now) return -3;
            uint32_t count = scope->operations[i].count;
            int sending = scope->operations[i].kind == 3;
            uint64_t tag = 1, value = 0;
            if (count && transfer_now >= scope->operations[i].deadline) { tag = 2; value = 10; }
            else if (count) {
                neoclr_socket_descriptor fd = scope->slots[slot].descriptor;
                int64_t transferred;
#ifdef NEOCLR_HTTPS_SERVER
                if (scope->slots[slot].tls) {
                    transferred = neoclr_tls_transfer(scope->slots[slot].tls, &fd, tls_io,
                        scope->operations[i].buffer, count, sending);
                    if (transferred == -1) continue;
                    if (transferred < 0) { tag = 2; value = 11; }
                    else value = (uint64_t)transferred;
                } else
#endif
                {
                    transferred = neoclr_os_transfer(fd, scope->operations[i].buffer, count, sending);
                    if (transferred == -2) return -3; /* Host signal-suppression setup failed. */
                    if (transferred < 0 && neoclr_os_retry(neoclr_os_error())) continue;
                    if (transferred < 0) { tag = 2; value = error_code(neoclr_os_error()); }
                    else if (!transferred && sending) { tag = 2; value = 11; }
                    else value = (uint64_t)transferred;
                }
            }
#ifdef NEOCLR_HTTPS_SERVER
            if (tag == 2) neoclr_tls_abort(scope->slots[slot].tls);
#endif
            if (tag == 1 && !sending && value) {
                void *array = NULL;
                if (neoclr_gc_host_root_read_v1(context, scope->operations[i].buffer_root, &array)) return -3;
                uint64_t header, length;
                memcpy(&header, array, 8); memcpy(&length, (unsigned char *)array + 8, 8);
                memcpy((unsigned char *)array + 16 + scope->operations[i].offset, scope->operations[i].buffer, (size_t)value);
                if (header == UINT64_C(0x80000002))
                    memset((unsigned char *)array + 16 + length + scope->operations[i].offset, 1, (size_t)value);
            }
            scope->operations[i].tag = tag; scope->operations[i].value = value;
            scope->operations[i].state = 2; release_transfer(scope, i);
        }
        if (scope->operations[i].state == 1 && scope->operations[i].kind == 1) {
            unsigned listener = 0, slot = 0;
            while (listener < 64 && scope->slots[listener].id != scope->operations[i].listener) listener++;
            if (listener == 64) return -3;
            neoclr_socket_descriptor fd = accept(scope->slots[listener].descriptor, NULL, NULL);
            if (fd == NEOCLR_INVALID_SOCKET && neoclr_os_retry(neoclr_os_error())) continue;
            uint64_t tag = 2, value = fd == NEOCLR_INVALID_SOCKET ? neoclr_accept_error_code(neoclr_os_error()) : 0;
            if (fd != NEOCLR_INVALID_SOCKET) {
                while (slot < 64 && scope->slots[slot].id) slot++;
                uint64_t id = new_operation_id();
                if (slot == 64) value = 14;
                else if (!id) value = 4;
                else if (neoclr_os_configure(fd)) value = neoclr_accept_error_code(neoclr_os_error());
                else {
                    scope->slots[slot].id = id; scope->slots[slot].descriptor = fd;
                    scope->slots[slot].listener = 0; tag = 5; value = id;
#ifdef NEOCLR_HTTPS_SERVER
                    scope->slots[slot].tls = neoclr_tls_session_new(scope->tls_config);
                    if (!scope->slots[slot].tls) { scope->slots[slot].id = 0; tag = 2; value = 4; }
#endif
                }
                if (tag == 2) neoclr_os_close(fd);
            }
            scope->operations[i].tag = tag; scope->operations[i].value = value;
            scope->operations[i].state = 2;
        }
        if (scope->operations[i].state == 2) {
            if (scope->operations[i].kind == 7 && (i != first_submission || queued_first)) continue;
            scope->operations[i].state = 3;
            scope->poll_cursor = (i + 1) % 64;
            scope->prefer_runnable = 1;
            *callback = scope->operations[i].callback;
            if (scope->operations[i].kind == 6 || scope->operations[i].kind == 7) {
                scope->timer_delivery = *callback;
                memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
            }
            return 1;
        }
    }
    return take_runnable(scope, callback);
}
#endif

#ifdef NEOCLR_FILE_WATCH
/* This existing invocation resource scope also owns timers and task delivery.
 * The provider holds no guest pointers; scope teardown closes abandoned watchers. */
int32_t neoclr_file_watch_v1(int32_t operation, const neoclr_aot_text *path,
    const neoclr_aot_text *filter, int64_t handle, int32_t recursive,
    neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    if (operation == 0) {
        if (!path || !filter || !path->length || path->length > SIZE_MAX - 1 || filter->length > SIZE_MAX - 1 ||
            memchr(path->bytes, 0, (size_t)path->length) || memchr(filter->bytes, 0, (size_t)filter->length)) return publish(output, 2, 1);
        unsigned slot = 0;
        while (slot < 64 && scope->file_watches[slot]) slot++;
        if (slot == 64) return publish(output, 2, 9);
        char *p = malloc((size_t)path->length + 1), *f = malloc((size_t)filter->length + 1);
        if (!p || !f) { free(p); free(f); return 5; }
        memcpy(p, path->bytes, (size_t)path->length); p[path->length] = 0;
        memcpy(f, filter->bytes, (size_t)filter->length); f[filter->length] = 0;
        int64_t id = neoclr_filewatch_open_v1(p, f, recursive);
        free(p); free(f);
        if (id < 0) return publish(output, 2, (uint64_t)-id);
        scope->file_watches[slot] = id;
        return publish(output, 5, (uint64_t)id);
    }
    unsigned slot = 0;
    while (slot < 64 && scope->file_watches[slot] != handle) slot++;
    if (!handle || slot == 64) return publish(output, 2, 5);
    if (operation == 2) {
        neoclr_filewatch_close_v1(handle);
        scope->file_watches[slot] = 0;
        return publish(output, 1, 0);
    }
    if (operation != 1) return 3;
    unsigned char *bytes = malloc(65536);
    if (!bytes) return 5;
    int32_t length = neoclr_filewatch_read_v1(handle, bytes, 65536);
    if (length < 0) { free(bytes); return publish(output, 2, (uint64_t)-length); }
    int32_t status = neoclr_text_decode_utf8_host_bytes_rooted_v1(bytes, (uint64_t)length, &context->text, output);
    free(bytes);
    return status;
}
#endif
