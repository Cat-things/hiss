#include "hiss.h"

__declspec(dllexport) double gm_debugger(void) {
    return hiss_debugger_present();
}

__declspec(dllexport) double gm_verify(const char *root, const char *manifest, const char *key) {
    return hiss_verify_build(root, manifest, key);
}
