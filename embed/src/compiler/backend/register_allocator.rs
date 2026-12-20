// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.cc, src/compiler/backend/register-allocator.h
// What libv8.so has in another form than src/compiler/backend/register_allocator.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

impl LinearScanAllocator {
    pub unsafe fn update_deferred_fixed_ranges(this: *mut Self, block: *mut InstructionBlock) {
        if InstructionBlock::is_deferred(block) {
            let max = LifetimePosition::instruction_from_instruction_index(Self::last_deferred_instruction_index(
                this, block,
            ));
            // Adds range back to inactive, resolving resulting conflicts.
            let add_to_inactive = move |range: *mut LiveRange| {
                Self::add_to_inactive(this, range);
                // Splits other if it conflicts with range. Other is placed in unhandled
                // for later reallocation.
                let split_conflicting = move |range: *mut LiveRange,
                                              other: *mut LiveRange,
                                              update_caches: *mut function<
                    __policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>,
                >| {
                    if TopLevelLiveRange::is_fixed(LiveRange::top_level_mut(other)) {
                        return;
                    }
                    let mut reg = LiveRange::assigned_register(range);
                    if !matches!(FP_ALIASING, AliasingKind::Combine)
                        || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                    {
                        if LiveRange::assigned_register(other) != reg {
                            return;
                        }
                    } else if !RegisterConfiguration::are_aliases(
                        RegisterAllocationData::config(RegisterAllocator::data(this as *const RegisterAllocator)),
                        LiveRange::representation(range),
                        reg,
                        LiveRange::representation(other),
                        LiveRange::assigned_register(other),
                    ) {
                        return;
                    }
                    // The inactive range might conflict, so check whether we need to
                    // split and spill. We can look for the first intersection, as there
                    // cannot be any intersections in the past, as those would have been a
                    // conflict then.
                    let next_start = LiveRange::first_intersection(range, other);
                    if !next_start.is_valid() || next_start.gt(max) {
                        // There is no conflict or the conflict is outside of the current
                        // stretch of deferred code. In either case we can ignore the
                        // inactive range.
                        return;
                    }
                    // They overlap. So we need to split active and reschedule it
                    // for allocation.
                    trace!(
                        c"Resolving conflict of %d with deferred fixed for register %s\n".as_ptr(),
                        TopLevelLiveRange::vreg(LiveRange::top_level_mut(other)),
                        RegisterAllocator::register_name_machine_representation(
                            this as *const RegisterAllocator,
                            LiveRange::assigned_register(other),
                            LiveRange::representation(other)
                        )
                    );
                    let split_off = LiveRange::split_at(
                        other,
                        next_start,
                        RegisterAllocationData::allocation_zone(RegisterAllocator::data(
                            this as *const RegisterAllocator,
                        )),
                    );
                    // Try to get the same register after the deferred block.
                    LiveRange::set_controlflow_hint(split_off, LiveRange::assigned_register(other));
                    Self::add_to_unhandled(this, split_off);
                    function::call_2(update_caches, other);
                };
                // Now check for conflicts in active and inactive ranges. We might have
                // conflicts in inactive, as we do not do this check on every block
                // boundary but only on deferred/non-deferred changes but inactive
                // live ranges might become live on any block boundary.
                let range_2 = Self::active_live_ranges(this);
                for active in rt::values(ZoneVector::begin_mut(range_2), ZoneVector::end_mut(range_2)) {
                    {
                        rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>>);
                        function::<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>>::construct(
                            t.p(),
                            LinearScanAllocatorUpdateDeferredFixedRangesClosure { this_: this },
                        );
                        split_conflicting(range, active, t.live());
                    }
                }
                let mut reg: i32 = 0;
                while reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
                    'next: {
                        if (!matches!(FP_ALIASING, AliasingKind::Combine)
                            || !RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator))
                            && reg != LiveRange::assigned_register(range)
                        {
                            break 'next;
                        }
                        let range_3 = Self::inactive_live_ranges(this, reg);
                        for inactive in rt::values(ZoneVector::begin_mut(range_3), ZoneVector::end_mut(range_3)) {
                            if LiveRange::next_start(inactive).gt(max) {
                                break;
                            }
                            {
                                rt::temp!(
                                    t,
                                    function<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>>
                                );
                                function::<__policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)>>::construct(t.p(), LinearScanAllocatorUpdateDeferredFixedRangesClosure_2 { this_: this });
                                split_conflicting(range, inactive, t.live());
                            }
                        }
                    }
                    reg += 1;
                }
            };
            if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::General) {
                let range_2 = RegisterAllocationData::fixed_live_ranges_mut(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(ZoneVector::begin_mut(range_2), ZoneVector::end_mut(range_2)) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            add_to_inactive(current as *mut LiveRange);
                        }
                    }
                }
            } else if matches!(RegisterAllocator::mode(this as *const RegisterAllocator), RegisterKind::Double) {
                let range_2 = RegisterAllocationData::fixed_double_live_ranges_mut(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(ZoneVector::begin_mut(range_2), ZoneVector::end_mut(range_2)) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            add_to_inactive(current as *mut LiveRange);
                        }
                    }
                }
                if matches!(FP_ALIASING, AliasingKind::Combine)
                    && RegisterAllocator::check_fp_aliasing(this as *const RegisterAllocator)
                {
                    let range_3 = RegisterAllocationData::fixed_float_live_ranges(RegisterAllocator::data(
                        this as *const RegisterAllocator,
                    ));
                    for current in rt::values(ZoneVector::begin_mut(range_3), ZoneVector::end_mut(range_3)) {
                        if !current.is_null() {
                            if TopLevelLiveRange::is_deferred_fixed(current) {
                                add_to_inactive(current as *mut LiveRange);
                            }
                        }
                    }
                    let range_4 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                        this as *const RegisterAllocator,
                    ));
                    for current in rt::values(ZoneVector::begin_mut(range_4), ZoneVector::end_mut(range_4)) {
                        if !current.is_null() {
                            if TopLevelLiveRange::is_deferred_fixed(current) {
                                add_to_inactive(current as *mut LiveRange);
                            }
                        }
                    }
                }
            } else {
                let range_2 = RegisterAllocationData::fixed_simd128_live_ranges(RegisterAllocator::data(
                    this as *const RegisterAllocator,
                ));
                for current in rt::values(ZoneVector::begin_mut(range_2), ZoneVector::end_mut(range_2)) {
                    if !current.is_null() {
                        if TopLevelLiveRange::is_deferred_fixed(current) {
                            add_to_inactive(current as *mut LiveRange);
                        }
                    }
                }
            }
        } else {
            // Remove all ranges.
            let mut reg: i32 = 0;
            while reg < RegisterAllocator::num_registers(this as *const RegisterAllocator) {
                let mut it = ZoneVector::begin_mut(Self::inactive_live_ranges(this, reg));
                while it != ZoneVector::end_mut(Self::inactive_live_ranges(this, reg)) {
                    if TopLevelLiveRange::is_deferred_fixed(LiveRange::top_level_mut(*it)) {
                        it = ZoneVector::erase(Self::inactive_live_ranges(this, reg), it);
                    } else {
                        it = it.add(1);
                    }
                }
                reg += 1;
            }
        }
    }
}
