// main.c

#include <stdio.h>         // 用于 C 的 printf
#include <string.h>        // 用于 C 的 strcmp (字符串比较)
#include "rust_kv_store.h" // 核心：包含由 cbindgen 自动生成的头文件

// 辅助宏，用于检查 Rust 返回的状态码
// 如果状态不是 Ok，它会打印错误并退出程序
void check_status(Status status, const char *operation)
{
    if (status != Ok)
    {
        printf("C: ERROR during '%s'. Rust status code: %d\n", operation, status);
        // 我们可以调用 get_last_error() 来获取更详细的信息
        // (在这个例子中，它与 status 相同，但在更复杂的 API 中可能不同)
        printf("C: get_last_error() reports: %d\n", get_last_error());
        exit(1); // 失败时退出
    }
    printf("C: Success: %s\n", operation);
}

int main()
{
    printf("--- C Main Program Started ---\n");

    // 1. Create Store (知识点: 调用 Rust 的 Create)
    // -------------------------------------------------
    printf("\nC: Calling kv_store_create()...\n");
    // Rust 返回一个不透明指针 (句柄)
    KeyValueStore *store = kv_store_create();
    if (store == NULL)
    {
        printf("C: FATAL! Failed to create store.\n");
        return 1;
    }
    printf("C: Store created successfully. Handle: %p\n", (void *)store);

    // 2. Put data (知识点: C -> Rust 字符串传递)
    // -------------------------------------------------
    printf("\nC: Calling kv_store_put('hello', 'rust')...\n");
    // "hello" 和 "rust" 是 C 的 `const char*`
    // Rust 库 (通过 CStr) 会安全地借用它们
    Status put_status = kv_store_put(store, "hello", "rust");
    check_status(put_status, "kv_store_put('hello', 'rust')");

    printf("\nC: Calling kv_store_put('foo', 'bar')...\n");
    put_status = kv_store_put(store, "foo", "bar");
    check_status(put_status, "kv_store_put('foo', 'bar')");

    // 3. Get data (知识点: Rust -> C 字符串所有权转移)
    // -------------------------------------------------
    printf("\nC: Calling kv_store_get('hello')...\n");
    // Rust 返回一个 *新的*、*C 拥有所有权* 的 `char*`
    char *value_hello = kv_store_get(store, "hello");

    if (value_hello == NULL)
    {
        printf("C: ERROR! Failed to get 'hello'. Error code: %d\n", get_last_error());
    }
    else
    {
        printf("C: Got value: '%s'\n", value_hello);
        // 验证内容
        if (strcmp(value_hello, "rust") != 0)
        {
            printf("C: FATAL! Value mismatch!\n");
            return 1;
        }

        // 知识点: C 归还所有权
        // 我们已经用完了这个字符串，现在必须归还给 Rust 去释放
        printf("C: Calling kv_store_free_string() for 'hello' value...\n");
        kv_store_free_string(value_hello);
        value_hello = NULL; // (好习惯) 防止悬垂指针
    }

    // 4. Get non-existent data (知识点: C 处理 Rust 错误)
    // -------------------------------------------------
    printf("\nC: Calling kv_store_get('missing')...\n");
    char *value_missing = kv_store_get(store, "missing");

    if (value_missing == NULL)
    {
        // 这是预期的！
        Status err = get_last_error();
        printf("C: Correctly failed to get 'missing'. Error code: %d\n", err);
        if (err != GetErrorNotFound)
        {
            printf("C: FATAL! Expected 'GetErrorNotFound' but got %d\n", err);
            return 1;
        }
    }
    else
    {
        // 这不应该发生
        printf("C: ERROR! Got value for 'missing', but expected NULL: %s\n", value_missing);
        // 即使出错了，我们仍然“拥有”这块内存，必须释放它
        kv_store_free_string(value_missing);
        return 1;
    }

    // 5. Destroy store (知识点: C 归还句柄所有权)
    // -------------------------------------------------
    printf("\nC: Calling kv_store_destroy()...\n");
    // 我们将 Store 句柄归还给 Rust 进行最终释放
    kv_store_destroy(store);
    store = NULL; // (好习惯)
    printf("C: Store destroyed.\n");

    printf("\n--- C Main Program Finished ---\n");
    return 0;
}