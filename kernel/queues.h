// SPDX-License-Identifier: Apache-2.0
#ifndef NIRMAL_QUEUES_H
#define NIRMAL_QUEUES_H
#include <stdint.h>

// The host and both guest images use the same two independently linked
// instances. The interrupt adapter enforces ownership outside this ABI.
typedef int32_t operation(int32_t);
extern operation nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0;
extern operation nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1;
struct queue { operation *push, *pop, *count, *share; };
static const struct queue queues[2] = {
    {nirmal_export_push0, nirmal_export_pop0, nirmal_export_count0, nirmal_export_share0},
    {nirmal_export_push1, nirmal_export_pop1, nirmal_export_count1, nirmal_export_share1}
};

#endif
