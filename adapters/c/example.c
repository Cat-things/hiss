#include "hiss.h"
#include <stdio.h>

int main(void) {
    printf("Hiss %s\n", hiss_version());
    HissProtected *score = hiss_protected_new(42);
    if (!score) return 1;
    int64_t value = 0;
    int status = hiss_protected_get(score, &value);
    hiss_protected_free(score);
    return status != HISS_OK || value != 42;
}
