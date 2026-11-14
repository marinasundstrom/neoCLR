#ifndef NEOCLR_AOT_FILE_OUTPUT_H
#define NEOCLR_AOT_FILE_OUTPUT_H
#include "text-arena.h"
/* Blocking UTF-8 file output. Borrowed text is never retained.
 * Returns native fault status 0/3/5; writes output only on status 0.
 * Output is the managed WriteAllText protocol: 0 success, 1 invalid limit,
 * 2 invalid path, 3 missing path, 4 access denied, 5 nonregular file,
 * 6 write failure, 7 too large. Preflight errors never open/truncate the file.
 * Handles and temporary path storage are released before returning.
 */
int32_t neoclr_file_write_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output);
int32_t neoclr_file_append_utf8_v1(const neoclr_aot_text *path,
    const neoclr_aot_text *text, int32_t limit, int32_t *output);
/* Native-copy work; no managed pointers or callbacks cross to the worker. */
typedef struct neoclr_file_work neoclr_file_work;
neoclr_file_work *neoclr_file_work_create(const neoclr_aot_text *, const neoclr_aot_text *, int32_t, int32_t *);
int neoclr_file_work_start(neoclr_file_work *);
void neoclr_file_work_cancel(neoclr_file_work *);
int neoclr_file_work_poll(neoclr_file_work *, int32_t *);
void neoclr_file_work_release(neoclr_file_work *);
#endif
