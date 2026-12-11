// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_VOLUME_H
#define NIRMAL_VOLUME_H

// Optional, single-writer QEMU fixture. Keep interrupts disabled through
// mount and each commit. Failure disables all writes until the next mount.
// After a commit error, stop this session and remount to determine which
// generation survived. A failed final flush may have reached the medium.
extern unsigned volume_error,volume_command,volume_sector,volume_status;
int volume_mount(void);
int volume_commit(void);

#endif
