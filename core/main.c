#include "toaq.h"
#include <stdio.h>

int main(void) {
  Composer *composer = toaq_new();
  toaq_string_free(toaq_feed(composer, 'j').committed);
  toaq_string_free(toaq_feed(composer, 'i').committed);
  char *text = toaq_preedit(composer);
  puts(text);
  toaq_string_free(text);
  toaq_free(composer);
}
