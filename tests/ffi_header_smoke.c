#include "pqforge_hal.h"

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

_Static_assert(sizeof(pqforge_error_t) == 8, "pqforge_error_t must be 8 bytes");
_Static_assert(offsetof(pqforge_error_t, code) == 0, "error code must be first");
_Static_assert(offsetof(pqforge_error_t, detail) == 4, "error detail must be second");

_Static_assert(sizeof(pqforge_descriptor_t) == 32, "descriptor must be 32 bytes");
_Static_assert(offsetof(pqforge_descriptor_t, opcode) == 4, "opcode offset");
_Static_assert(offsetof(pqforge_descriptor_t, input_len) == 8, "input length offset");
_Static_assert(offsetof(pqforge_descriptor_t, key_handle) == 24, "key handle offset");
_Static_assert(offsetof(pqforge_descriptor_t, reserved) == 28, "descriptor reserved offset");

_Static_assert(sizeof(pqforge_completion_t) == 16, "completion must be 16 bytes");
_Static_assert(offsetof(pqforge_completion_t, status) == 4, "completion status offset");
_Static_assert(offsetof(pqforge_completion_t, reserved) == 12, "completion reserved offset");

_Static_assert(sizeof(pqforge_capabilities_t) == 16, "capabilities must be 16 bytes");
_Static_assert(offsetof(pqforge_capabilities_t, ring_depth) == 12, "ring depth offset");
_Static_assert(offsetof(pqforge_capabilities_t, reserved) == 14, "capabilities reserved offset");

_Static_assert(sizeof(pqforge_accelerator_t) == 8, "handle must be 64 bits");
_Static_assert(PQFORGE_OK == 0, "success status must be zero");

int main(void) {
    pqforge_accelerator_t handle = 0;
    pqforge_error_t error = pqforge_accelerator_create(&handle);
    assert(error.code == PQFORGE_OK);
    assert(handle != 0);
    assert(pqforge_hal_abi_version() == PQFORGE_ABI_VERSION);

    pqforge_capabilities_t capabilities = {0};
    error = pqforge_accelerator_capabilities(handle, &capabilities);
    assert(error.code == PQFORGE_OK);
    assert(capabilities.abi_version == PQFORGE_ABI_VERSION);
    assert(capabilities.reserved == 0);

    uint8_t status = 0xFF;
    error = pqforge_accelerator_status(handle, &status);
    assert(error.code == PQFORGE_OK);
    assert(status == PQFORGE_ACCELERATOR_READY);

    const uint8_t input[4] = {0x01, 0x02, 0x03, 0x04};
    error = pqforge_accelerator_shared_io_write(handle, 0, input, sizeof input);
    assert(error.code == PQFORGE_OK);
    uint8_t output[4] = {0};
    error = pqforge_accelerator_shared_io_read(handle, 0, output, sizeof output);
    assert(error.code == PQFORGE_OK);
    assert(memcmp(input, output, sizeof input) == 0);

    pqforge_descriptor_t descriptor = {0};
    descriptor.sequence = 1;
    descriptor.opcode = 16; /* SHA3-256 */
    descriptor.flags = 1;
    descriptor.input_len = 4;
    descriptor.output_len = 4;
    descriptor.input_addr = 0;
    descriptor.output_addr = 64;

    pqforge_completion_t completion = {0};
    error = pqforge_accelerator_submit(handle, &descriptor, &completion);
    assert(error.code == PQFORGE_OK);
    assert(completion.sequence == 1);
    assert(completion.status == 0);
    assert(completion.reserved == 0);

    uint32_t length = 99;
    error = pqforge_accelerator_ring_len(handle, &length);
    assert(error.code == PQFORGE_OK);
    assert(length == 0);

    descriptor.sequence = 2;
    error = pqforge_accelerator_ring_push(handle, &descriptor);
    assert(error.code == PQFORGE_OK);
    error = pqforge_accelerator_ring_len(handle, &length);
    assert(error.code == PQFORGE_OK);
    assert(length == 1);
    error = pqforge_accelerator_ring_pop(handle, &completion);
    assert(error.code == PQFORGE_OK);
    assert(completion.sequence == 2);

    assert(pqforge_accelerator_zeroize(handle).code == PQFORGE_OK);
    assert(pqforge_accelerator_destroy(handle).code == PQFORGE_OK);
    assert(pqforge_accelerator_destroy(handle).code == PQFORGE_INVALID_ARGUMENT);
    assert(pqforge_accelerator_create(NULL).code == PQFORGE_INVALID_ARGUMENT);
    return 0;
}
