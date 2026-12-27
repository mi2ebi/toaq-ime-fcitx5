#pragma once

#include <stdbool.h>
#include <stdint.h>

typedef struct Composer Composer;

typedef struct ToaqFeed {
  bool consumed;
  char *committed;
} ToaqFeed;

#ifdef __cplusplus
extern "C" {
#endif

Composer *toaq_new(void);
void toaq_free(Composer *ptr);

char *toaq_preedit(Composer *ptr);
char *toaq_flush(Composer *ptr);
void toaq_string_free(char *ptr);

bool toaq_backspace(Composer *ptr);
ToaqFeed toaq_feed(Composer *ptr, uint32_t key);

#ifdef __cplusplus
}
#endif
