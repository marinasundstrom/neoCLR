/* Invocation adapter. Included by the existing owner completion host; file work
 * itself has no socket dependency. Kind 10 is private, never a public handle ABI. */
static void release_file_append(neoclr_socket_scope *scope, unsigned i) {
    neoclr_file_work *work = scope->operations[i].file;
    if (work) { neoclr_file_work_cancel(work); neoclr_file_work_release(work); }
    scope->operations[i].file = NULL;
}
int32_t neoclr_file_append_start_v1(const neoclr_aot_text *path, const neoclr_aot_text *text,
    int32_t limit, void *callback, neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !path || !text || !callback || !output) return 3;
    /* Preflight remains prior to admission even when the operation table is full. */
    int32_t error = 0;
    neoclr_file_work *work = neoclr_file_work_create(path, text, limit, &error);
    if (!work) return publish(output, 2, (uint64_t)error);
    unsigned slot = 0, count = 0;
    while (slot < 64 && scope->operations[slot].state) slot++;
    for (unsigned i = 0; i < 64; i++) count += scope->operations[i].state && scope->operations[i].kind == 10;
    uint64_t id = new_operation_id(), root = 0;
    if (slot == 64 || count >= 8 || !id) { neoclr_file_work_release(work); return publish(output, 2, 8); }
    int32_t status = neoclr_gc_host_root_create_v1(context, callback, &root);
    if (status) { neoclr_file_work_release(work); return status; }
    if (neoclr_file_work_start(work)) {
        neoclr_gc_host_root_release_v1(context, root); neoclr_file_work_release(work);
        return publish(output, 2, 8);
    }
    scope->operations[slot].id = id; scope->operations[slot].kind = 10;
    scope->operations[slot].state = 1; scope->operations[slot].file = work;
    scope->operations[slot].callback = root;
    return publish(output, 5, id);
}
int32_t neoclr_file_append_cancel_v1(uint64_t id, neoclr_aot_context *context, int32_t *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (id && scope->operations[i].id == id && scope->operations[i].kind == 10) {
        *output = scope->operations[i].state == 1;
        if (*output) neoclr_file_work_cancel(scope->operations[i].file);
        return 0;
    }
    return 3;
}
int32_t neoclr_file_append_result_v1(uint64_t id, neoclr_aot_context *context, void *output) {
    neoclr_socket_scope *scope = find_scope(context);
    if (!scope || !output) return 3;
    for (unsigned i = 0; i < 64; i++) if (id && scope->operations[i].id == id && scope->operations[i].kind == 10) {
        if (scope->operations[i].state != 3) return 3;
        uint64_t value = scope->operations[i].value;
        if (neoclr_gc_host_root_release_v1(context, scope->operations[i].callback)) return 3;
        release_file_append(scope, i); memset(&scope->operations[i], 0, sizeof(scope->operations[i]));
        return publish(output, 2, value);
    }
    return 3;
}
