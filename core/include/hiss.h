/*
 * Hiss: open-source cross-engine anticheat, native core C API.
 * Keep in sync with core/src/ffi.rs.
 *
 * Return codes: HISS_OK (0) or a negative HISS_ERR_*. After an error,
 * hiss_last_error() returns a per-thread message, valid until the next call.
 */
#ifndef HISS_H
#define HISS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define HISS_OK               0
#define HISS_ERR_INVALID_ARG -1
#define HISS_ERR_IO          -2
#define HISS_ERR_FORMAT      -3
#define HISS_ERR_KEY         -4
#define HISS_ERR_SIGNATURE   -5
#define HISS_ERR_TAMPERED    -6
#define HISS_ERR_PANIC      -99

/* Bits returned by hiss_verify_build when it succeeds. */
#define HISS_VERIFY_MODIFIED 1
#define HISS_VERIFY_MISSING  2
#define HISS_VERIFY_EXTRA    4

/* Status codes returned by hiss_drift_tick. */
#define HISS_DRIFT_WARMUP            0
#define HISS_DRIFT_OK                1
#define HISS_DRIFT_GAME_CLOCK_FAST   2
#define HISS_DRIFT_SYSTEM_CLOCK_FAST 3
#define HISS_DRIFT_INVALID_DELTA     4

typedef struct HissDrift HissDrift;
typedef struct HissProtected HissProtected;

const char *hiss_version(void);
const char *hiss_last_error(void);

/* Checks the manifest signature, then the files. Returns 0 if intact,
 * HISS_VERIFY_* bits if not, or a negative error code. */
int32_t hiss_verify_build(const char *build_root,
                          const char *manifest_path,
                          const char *public_key_hex);

/* 1 = debugger detected, 0 = not detected, -1 = unsupported platform. */
int32_t hiss_debugger_present(void);

/* max_ratio <= 0 uses the default (1.10). Feed the UNSCALED frame delta. */
HissDrift *hiss_drift_new(double max_ratio);
int32_t hiss_drift_tick(HissDrift *drift, double delta_secs, double *out_ratio);
void hiss_drift_free(HissDrift *drift);

/* Floats: store their bit pattern (e.g. memcpy a double into int64_t). */
HissProtected *hiss_protected_new(int64_t value);
int32_t hiss_protected_set(HissProtected *p, int64_t value);
int32_t hiss_protected_get(const HissProtected *p, int64_t *out);
void hiss_protected_free(HissProtected *p);

#ifdef __cplusplus
}
#endif

#endif /* HISS_H */
