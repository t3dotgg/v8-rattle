// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/tracing-controller.cc

use crate::imports::{strcmp, strdup};
use crate::include::libplatform::v8_tracing::{
    TraceBuffer, TraceConfig, TraceObject, TracingController, TracingController_VTABLE,
};
use crate::include::v8_platform::{TracingController_TraceStateObserver, TracingController_TraceStateObserver_vtable};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_release, memory_order_seq_cst};
use crate::lib::__hash_table::{__Cr_op_ne_T_T_abc4b, __hash_const_iterator_d6f4};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_ConvertableToTraceFormat, unique_ptr_Mutex, unique_ptr_TraceBuffer, unique_ptr_TraceConfig,
};
use crate::lib::unordered_set::unordered_set_TraceStateObserver_ptr;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Store_i8, Release_Store_isize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{ThreadTicks, TimeTicks};
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;

pub const kMaxCategoryGroups: usize = 200;

/// Parallel arrays g_category_groups and g_category_group_enabled are separate
/// so that a pointer to a member of g_category_group_enabled can be easily
/// converted to an index into g_category_groups. This allows macros to deal
/// only with char enabled pointers from g_category_group_enabled, and we can
/// convert internally to determine the category name from the char enabled
/// pointer.
pub static g_category_groups: rt::Global<[*const i8; kMaxCategoryGroups]> = rt::Global::new(rt::filled(
    [
        c"toplevel".as_ptr(),
        c"tracing categories exhausted; must increase kMaxCategoryGroups".as_ptr(),
        c"__metadata".as_ptr(),
    ],
    std::ptr::null::<i8>(),
));

/// The enabled flag is char instead of bool so that the API can be used from C.
pub static g_category_group_enabled: rt::Global<[u8; kMaxCategoryGroups]> = rt::Global::zeroed();

/// Metadata category not used in V8.
/// const int g_category_metadata = 2;
pub const g_num_builtin_categories: i32 = 3;

/// Skip default categories.
pub static g_category_index: rt::Global<isize> = rt::Global::new(g_num_builtin_categories as isize);

impl TracingController {
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut crate::include::v8_platform::TracingController) =
            crate::include::v8_platform::TracingController::new();
        (*this).base.vptr = &raw const TracingController_VTABLE.0.0.slots as *const rt::Table;
        (*this).mutex_ = unique_ptr_Mutex::new_157();
        (*this).trace_config_ = unique_ptr_TraceConfig::new_157();
        (*this).recording_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).observers_ = unordered_set_TraceStateObserver_ptr::new();
        (*this).trace_buffer_ = unique_ptr_TraceBuffer::new_157();
        let p_1 = rt::operator_new(size_of::<Mutex>()) as *mut Mutex;
        Mutex::ctor(p_1);
        unique_ptr_Mutex::reset_Mutex_ptr(&raw mut (*this).mutex_, p_1);
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TracingController_VTABLE.0.0.slots as *const rt::Table;
        Self::StopTracing(this);
        {
            // Free memory for category group names allocated via strdup.
            let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
            let mut i = (*g_category_index.p()).wrapping_sub(1) as usize;
            while i >= g_num_builtin_categories as usize {
                let group = *(g_category_groups.p() as *mut *const i8).add(i);
                *(g_category_groups.p() as *mut *const i8).add(i) = std::ptr::null::<i8>();
                rt::free(group as *mut rt::c_void);
                i = i.wrapping_sub(1);
            }
            *g_category_index.p() = g_num_builtin_categories as isize;
        }
        unique_ptr_TraceBuffer::__Cr_dtor_b5e06(&raw mut (*this).trace_buffer_);
        unordered_set_TraceStateObserver_ptr::__Cr_dtor_eee2f(&raw mut (*this).observers_);
        unique_ptr_TraceConfig::__Cr_dtor_83b9c(&raw mut (*this).trace_config_);
        unique_ptr_Mutex::__Cr_dtor_902a4(&raw mut (*this).mutex_);
        crate::include::v8_platform::TracingController::dtor(
            this as *mut crate::include::v8_platform::TracingController,
        );
    }

    /// Takes ownership of |trace_buffer|.
    pub unsafe fn Initialize(this: *mut Self, trace_buffer: *mut TraceBuffer) {
        unique_ptr_TraceBuffer::reset_TraceBuffer_ptr(&raw mut (*this).trace_buffer_, trace_buffer);
    }

    pub unsafe fn CurrentTimestampMicroseconds(this: *mut Self) -> isize { TimeTicks::Now().base.ToInternalValue() }

    pub unsafe fn CurrentCpuTimestampMicroseconds(this: *mut Self) -> isize {
        ThreadTicks::Now().base.ToInternalValue()
    }

    pub unsafe fn AddTraceEvent(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
    ) -> usize {
        let now_us: isize = Self::CurrentTimestampMicroseconds(this);
        Self::AddTraceEventWithTimestamp(
            this,
            phase,
            category_enabled_flag,
            name,
            scope,
            id,
            bind_id,
            num_args,
            arg_names,
            arg_types,
            arg_values,
            arg_convertables,
            flags,
            now_us,
        )
    }

    pub unsafe fn AddTraceEventWithTimestamp(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        let cpu_now_us: isize = Self::CurrentCpuTimestampMicroseconds(this);
        let mut handle: usize = 0;
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).recording_.base,
            memory_order_acquire,
        ) {
            let this_1 = (*this).trace_buffer_.op_arrow();
            let trace_object: *mut TraceObject =
                TraceBufferRingBuffer::AddTraceEvent(this_1 as *mut TraceBufferRingBuffer, &raw mut handle);
            if !trace_object.is_null() {
                {
                    let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
                    TraceObject::Initialize(
                        trace_object,
                        phase,
                        category_enabled_flag,
                        name,
                        scope,
                        id,
                        bind_id,
                        num_args,
                        arg_names,
                        arg_types,
                        arg_values,
                        arg_convertables,
                        flags,
                        timestamp,
                        cpu_now_us,
                    );
                }
            }
        }
        handle
    }

    pub unsafe fn UpdateTraceEventDuration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
        let now_us: isize = Self::CurrentTimestampMicroseconds(this);
        let cpu_now_us: isize = Self::CurrentCpuTimestampMicroseconds(this);
        let this_1 = (*this).trace_buffer_.op_arrow();
        let trace_object: *mut TraceObject =
            TraceBufferRingBuffer::GetEventByHandle(this_1 as *mut TraceBufferRingBuffer, handle);
        if trace_object.is_null() {
            return;
        }
        TraceObject::UpdateDuration(trace_object, now_us, cpu_now_us);
    }

    pub unsafe fn GetCategoryGroupName(category_group_enabled: *const u8) -> *const i8 {
        // Calculate the index of the category group by finding
        // category_group_enabled in g_category_group_enabled array.
        let category_begin = g_category_group_enabled.p() as *mut u8 as usize;
        let category_ptr = category_group_enabled as usize;
        // Check for out of bounds category pointers.
        let category_index = category_ptr.wrapping_sub(category_begin);
        *(g_category_groups.p() as *mut *const i8).add(category_index)
    }

    pub unsafe fn StartTracing(this: *mut Self, trace_config: *mut TraceConfig) {
        unique_ptr_TraceConfig::reset_TraceConfig_ptr(&raw mut (*this).trace_config_, trace_config);
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).recording_.base, true, memory_order_release);
        let mut observers_copy = unordered_set_TraceStateObserver_ptr::new();
        let _observers_copy = rt::guard(&raw mut observers_copy);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
            Self::UpdateCategoryGroupEnabledFlags(this);
            unordered_set_TraceStateObserver_ptr::op_assign_unordered_set_TraceStateObserver_ptr_ref(
                &raw mut observers_copy,
                &raw const (*this).observers_,
            );
        }
        let mut begin_1 = unordered_set_TraceStateObserver_ptr::__Cr_begin_aca29(&raw mut observers_copy);
        let end_1 = unordered_set_TraceStateObserver_ptr::__Cr_end_58833(&raw mut observers_copy);
        while __Cr_op_ne_T_T_abc4b::<*mut TracingController_TraceStateObserver, *mut TracingController_TraceStateObserver>(
            begin_1, end_1,
        ) {
            let o = *begin_1.op_deref();
            ((**(o as *const *const TracingController_TraceStateObserver_vtable)).OnTraceEnabled)(o);
            __hash_const_iterator_d6f4::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn StopTracing(this: *mut Self) {
        let mut expected = true;
        if !<__Cr___atomic_base_65f19<bool>>::compare_exchange_strong(
            &raw mut (*this).recording_.base,
            &raw mut expected,
            false,
            memory_order_seq_cst,
        ) {
            return;
        }
        Self::UpdateCategoryGroupEnabledFlags(this);
        let mut observers_copy = unordered_set_TraceStateObserver_ptr::new();
        let _observers_copy = rt::guard(&raw mut observers_copy);
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
            unordered_set_TraceStateObserver_ptr::op_assign_unordered_set_TraceStateObserver_ptr_ref(
                &raw mut observers_copy,
                &raw const (*this).observers_,
            );
        }
        let mut begin_1 = unordered_set_TraceStateObserver_ptr::__Cr_begin_aca29(&raw mut observers_copy);
        let end_1 = unordered_set_TraceStateObserver_ptr::__Cr_end_58833(&raw mut observers_copy);
        while __Cr_op_ne_T_T_abc4b::<*mut TracingController_TraceStateObserver, *mut TracingController_TraceStateObserver>(
            begin_1, end_1,
        ) {
            let o = *begin_1.op_deref();
            ((**(o as *const *const TracingController_TraceStateObserver_vtable)).OnTraceDisabled)(o);
            __hash_const_iterator_d6f4::op_inc(&raw mut begin_1);
        }
        {
            let _lock_2 = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
            let this_1 = (*this).trace_buffer_.op_arrow();
            TraceBufferRingBuffer::Flush(this_1 as *mut TraceBufferRingBuffer);
        }
    }

    pub unsafe fn UpdateCategoryGroupEnabledFlag(this: *mut Self, category_index: usize) {
        let mut enabled_flag: u8 = 0;
        let category_group = *(g_category_groups.p() as *mut *const i8).add(category_index);
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).recording_.base,
            memory_order_acquire,
        ) && TraceConfig::IsCategoryGroupEnabled((*this).trace_config_.op_arrow(), category_group)
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        // TODO(fmeawad): EventCallback and ETW modes are not yet supported in V8.
        // TODO(primiano): this is a temporary workaround for catapult:#2341,
        // to guarantee that metadata events are always added even if the category
        // filter is "-*". See crbug.com/618054 for more details and long-term fix.
        if <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).recording_.base,
            memory_order_acquire,
        ) && strcmp(category_group, c"__metadata".as_ptr()) == 0
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        Relaxed_Store_i8((g_category_group_enabled.p() as *mut u8).add(category_index) as *mut i8, enabled_flag as i8);
    }

    pub unsafe fn UpdateCategoryGroupEnabledFlags(this: *mut Self) {
        let category_index = Acquire_Load_isize(g_category_index.p()) as usize;
        for i in 0..category_index {
            Self::UpdateCategoryGroupEnabledFlag(this, i);
        }
    }

    /// v8::TracingController implementation.
    pub unsafe fn GetCategoryGroupEnabled(this: *mut Self, category_group: *const i8) -> *const u8 {
        // Check that category group does not contain double quote
        // The g_category_groups is append only, avoid using a lock for the fast path.
        let mut category_index = Acquire_Load_isize(g_category_index.p()) as usize;
        // Search for pre-existing category group.
        for i in 0..category_index {
            if strcmp(*(g_category_groups.p() as *mut *const i8).add(i), category_group) == 0 {
                return (g_category_group_enabled.p() as *mut u8).add(i);
            }
        }
        // Slow path. Grab the lock.
        let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
        // Check the list again with lock in hand.
        category_index = Acquire_Load_isize(g_category_index.p()) as usize;
        for i in 0..category_index {
            if strcmp(*(g_category_groups.p() as *mut *const i8).add(i), category_group) == 0 {
                return (g_category_group_enabled.p() as *mut u8).add(i);
            }
        }
        // Create a new category group.
        // Check that there is a slot for the new category_group.
        let category_group_enabled: *mut u8;
        if category_index < kMaxCategoryGroups {
            // Don't hold on to the category_group pointer, so that we can create
            // category groups with strings not known at compile time (this is
            // required by SetWatchEvent).
            let new_group = strdup(category_group) as *const i8;
            *(g_category_groups.p() as *mut *const i8).add(category_index) = new_group;
            // Note that if both included and excluded patterns in the
            // TraceConfig are empty, we exclude nothing,
            // thereby enabling this category group.
            Self::UpdateCategoryGroupEnabledFlag(this, category_index);
            category_group_enabled = (g_category_group_enabled.p() as *mut u8).add(category_index);
            // Update the max index now.
            Release_Store_isize(g_category_index.p(), category_index.wrapping_add(1) as isize);
        } else {
            category_group_enabled = &raw mut (*g_category_group_enabled.p())[1];
        }
        category_group_enabled
    }

    pub unsafe fn AddTraceStateObserver(this: *mut Self, observer: *mut TracingController_TraceStateObserver) {
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
            unordered_set_TraceStateObserver_ptr::__Cr_insert_T_f4005(&raw mut (*this).observers_, &raw const observer);
            if !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                &raw const (*this).recording_.base,
                memory_order_acquire,
            ) {
                return;
            }
        }
        // Fire the observer if recording is already in progress.
        ((**(observer as *const *const TracingController_TraceStateObserver_vtable)).OnTraceEnabled)(observer);
    }

    pub unsafe fn RemoveTraceStateObserver(this: *mut Self, observer: *mut TracingController_TraceStateObserver) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new((*this).mutex_.get()));
        unordered_set_TraceStateObserver_ptr::__Cr_erase_T_df66b(&raw mut (*this).observers_, &raw const observer);
    }
}
