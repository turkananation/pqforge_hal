// Smoke test for the generated register header: every assertion here is a
// cross-check that firmware can rely on the published layout.

#include "pqforge_hal_regs.hpp"

#include <cstddef>
#include <cstdint>

namespace regs = pqforge::regs;

static_assert(regs::kDescriptorSlotBytes == 32, "descriptor must stay 32 bytes");
static_assert(regs::kCompletionSlotBytes == 16, "completion must stay 16 bytes");
static_assert(regs::kH2dRingEntryBytes == regs::kDescriptorSlotBytes, "H2D entry size");
static_assert(regs::kD2hRingEntryBytes == regs::kCompletionSlotBytes, "D2H entry size");
static_assert(regs::kH2dRingBytes == regs::kH2dRingEntries * regs::kH2dRingEntryBytes,
              "H2D ring must hold real descriptors");
static_assert(regs::kD2hRingBytes == regs::kD2hRingEntries * regs::kD2hRingEntryBytes,
              "D2H ring must hold real completions");
static_assert(regs::kOtpAbsoluteOffset + regs::kOtpBytes <= regs::kMailboxWindowOffset ||
                  regs::kOtpAbsoluteOffset >= regs::kMailboxWindowOffset + regs::kMailboxWindowBytes,
              "OTP must never live in the mailbox window");
static_assert(offsetof(regs::CsrBlock, version) == regs::kCsrVersion, "CSR version offset");
static_assert(offsetof(regs::CsrBlock, h2d_ring) == regs::kH2dRingOffset, "H2D ring offset");
static_assert(offsetof(regs::MailboxBlock, d2h_ring) == regs::kD2hRingOffset, "D2H ring offset");
static_assert(offsetof(regs::ReservedBlock, otp) == regs::kOtpOffset, "OTP offset");
static_assert(regs::kSharedIoBytes == regs::kSharedIoWindowBytes, "shared I/O capacity");

int main() { return 0; }
