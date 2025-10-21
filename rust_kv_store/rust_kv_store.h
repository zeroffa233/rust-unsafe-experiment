#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

/**
 * 用于表示不同的错误状态。
 */
typedef enum Status {
  Ok = 0,
  NullArg = -1,
  InvalidUtf8 = -2,
  GetErrorNotFound = -3,
  Panic = -100,
} Status;

typedef struct KeyValueStore KeyValueStore;

enum Status get_last_error(void);

extern int printf(const char *format, ...);

struct KeyValueStore *kv_store_create(void);

void kv_store_destroy(struct KeyValueStore *store_ptr);

enum Status kv_store_put(struct KeyValueStore *store_ptr,
                         const char *key_ptr,
                         const char *value_ptr);

char *kv_store_get(struct KeyValueStore *store_ptr, const char *key_ptr);

void kv_store_free_string(char *s_ptr);
