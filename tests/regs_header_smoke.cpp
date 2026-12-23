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

// Access policies must match the documented semantics of each register.
static_assert(regs::kCsrStatusAccess == regs::Access::ReadOnly, "CSR status is read-only");
static_assert(regs::kMailboxStatusAccess == regs::Access::ReadOnly,
              "mailbox status is read-only");
static_assert(regs::kKeyVaultDataAccess == regs::Access::WriteOnly,
              "key vault data is write-only");
static_assert(regs::kReservedMagicAccess == regs::Access::ReadOnly,
              "reserved magic is read-only");

// Secure element register block: inside the reserved window, before the OTP.
static_assert(regs::kSeDomainCount == 5, "SE domain count");
static_assert(regs::kSeStatusAccess == regs::Access::ReadOnly, "SE status is read-only");
static_assert(regs::kSeDomainAccess == regs::Access::ReadWrite, "SE domain is read-write");
static_assert(regs::kSeCounterAccess == regs::Access::ReadOnly, "SE counter is read-only");
static_assert(regs::kSeCounterTargetAccess == regs::Access::WriteOnly,
              "SE target is write-only");
static_assert(regs::kSeOtpFloorAccess == regs::Access::WriteOnly, "SE floor is write-only");
static_assert(regs::kSeOtpFloorValueAccess == regs::Access::ReadOnly,
              "SE floor value is read-only");
static_assert(regs::kSeErrorAccess == regs::Access::ReadOnly, "SE error is read-only");
static_assert(regs::kSeStatus == 0x008u, "SE status offset");
static_assert(regs::kSeDomain == 0x00Cu, "SE domain offset");
static_assert(regs::kSeCounter == 0x010u, "SE counter offset");
static_assert(regs::kSeCounterTarget == 0x014u, "SE target offset");
static_assert(regs::kSeOtpFloor == 0x018u, "SE floor offset");
static_assert(regs::kSeOtpFloorValue == 0x01Cu, "SE floor value offset");
static_assert(regs::kSeError == 0x020u, "SE error offset");
static_assert(regs::kSeError + 4u <= regs::kOtpOffset, "SE block must not overlap OTP");
static_assert(regs::kSeStatusPresent == (std::uint32_t{1} << 0), "SE present bit");
static_assert(regs::kSeStatusReady == (std::uint32_t{1} << 1), "SE ready bit");
static_assert(regs::kSeStatusRollbackLatched == (std::uint32_t{1} << 2),
              "SE rollback latch bit");
static_assert(offsetof(regs::ReservedBlock, se_status) == regs::kSeStatus, "SE status offset");
static_assert(offsetof(regs::ReservedBlock, se_domain) == regs::kSeDomain, "SE domain offset");
static_assert(offsetof(regs::ReservedBlock, se_counter) == regs::kSeCounter,
              "SE counter offset");
static_assert(offsetof(regs::ReservedBlock, se_counter_target) == regs::kSeCounterTarget,
              "SE target offset");
static_assert(offsetof(regs::ReservedBlock, se_otp_floor) == regs::kSeOtpFloor,
              "SE floor offset");
static_assert(offsetof(regs::ReservedBlock, se_otp_floor_value) == regs::kSeOtpFloorValue,
              "SE floor value offset");
static_assert(offsetof(regs::ReservedBlock, se_error) == regs::kSeError, "SE error offset");

int main() { return 0; }
