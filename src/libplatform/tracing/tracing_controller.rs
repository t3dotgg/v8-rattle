// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/tracing-controller.cc

use crate::imports::{strcmp, strdup};
use crate::include::v8_platform;
use crate::include::libplatform::v8_tracing::{
    TRACING_CONTROLLER_VTABLE, TraceBuffer, TraceConfig, TraceObject, TracingController,
};
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver};
use crate::lib::atomic::{
    AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl,
};
use crate::lib::hash_table::{__hash_const_iterator, __hash_node, ne_hash_const_iterator};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::unordered_set::UnorderedSetTraceStateObserver;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_store_i8, release_store_isize};
use crate::src::base::lazy_instance::Construct;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{ThreadTicks, TimeTicks};
#[cfg(not(feature = "libv8.so"))]
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;

pub const MAX_CATEGORY_GROUPS: usize = 200;

/// Parallel arrays g_category_groups and g_category_group_enabled are separate
/// so that a pointer to a member of g_category_group_enabled can be easily
/// converted to an index into g_category_groups. This allows macros to deal
/// only with char enabled pointers from g_category_group_enabled, and we can
/// convert internally to determine the category name from the char enabled
/// pointer.
pub static G_CATEGORY_GROUPS: rt::Global<[*const i8; MAX_CATEGORY_GROUPS]> = rt::Global::new(rt::filled(
    [
        c"toplevel".as_ptr(),
        c"tracing categories exhausted; must increase kMaxCategoryGroups".as_ptr(),
        c"__metadata".as_ptr(),
    ],
    std::ptr::null::<i8>(),
));

/// The enabled flag is char instead of bool so that the API can be used from C.
pub static G_CATEGORY_GROUP_ENABLED: rt::Global<[u8; MAX_CATEGORY_GROUPS]> = rt::Global::zeroed();

/// Indexes here have to match the g_category_groups array indexes above.
pub const G_CATEGORY_CATEGORIES_EXHAUSTED: i32 = 1;

/// Metadata category not used in V8.
/// const int g_category_metadata = 2;
pub const G_NUM_BUILTIN_CATEGORIES: i32 = 3;

/// Skip default categories.
pub static G_CATEGORY_INDEX: rt::Global<isize> = rt::Global::new(G_NUM_BUILTIN_CATEGORIES as isize);

impl TracingController {
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut v8_platform::TracingController) = v8_platform::TracingController::new();
        (*this).base.vptr = rt::table!(TRACING_CONTROLLER_VTABLE);
        (*this).mutex = unique_ptr::<Mutex, default_delete<Mutex>>::new();
        (*this).trace_config = unique_ptr::<TraceConfig, default_delete<TraceConfig>>::new();
        (*this).recording = AtomicBool::from_d(false);
        (*this).observers = UnorderedSetTraceStateObserver::new();
        (*this).trace_buffer = unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::new();
        let p = rt::operator_new(size_of::<Mutex>()) as *mut Mutex;
        Mutex::construct(p);
        unique_ptr::<Mutex, default_delete<Mutex>>::reset::<()>(&raw mut (*this).mutex, p);
    }
}

rt::forward!(TracingController as Construct: construct(this: *mut Self) = Self::construct);

impl TracingController {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRACING_CONTROLLER_VTABLE);
        Self::stop_tracing(this);
        {
            // Free memory for category group names allocated via strdup.
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            let mut i = (*G_CATEGORY_INDEX.p()).wrapping_sub(1) as usize;
            while i >= G_NUM_BUILTIN_CATEGORIES as usize {
                let group = *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i);
                *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i) = std::ptr::null::<i8>();
                rt::free(group as *mut rt::c_void);
                i -= 1;
            }
            *G_CATEGORY_INDEX.p() = G_NUM_BUILTIN_CATEGORIES as isize;
        }
        unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::destroy::<(), (), ()>(&raw mut (*this).trace_buffer);
        UnorderedSetTraceStateObserver::destroy(&raw mut (*this).observers);
        unique_ptr::<TraceConfig, default_delete<TraceConfig>>::destroy_2::<()>(&raw mut (*this).trace_config);
        unique_ptr::<Mutex, default_delete<Mutex>>::destroy_2::<()>(&raw mut (*this).mutex);
        v8_platform::TracingController::destroy(this as *mut v8_platform::TracingController);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Takes ownership of |trace_buffer|.
    pub unsafe fn initialize(this: *mut Self, trace_buffer: *mut TraceBuffer) {
        unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).trace_buffer,
            trace_buffer,
        );
    }

    pub unsafe fn current_timestamp_microseconds(this: *mut Self) -> isize { TimeTicks::now().base.to_internal_value() }

    pub unsafe fn current_cpu_timestamp_microseconds(this: *mut Self) -> isize {
        ThreadTicks::now().base.to_internal_value()
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_trace_event(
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
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
    ) -> usize {
        let now_us = Self::current_timestamp_microseconds(this);
        Self::add_trace_event_with_timestamp(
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_trace_event_with_timestamp(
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
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        let cpu_now_us = Self::current_cpu_timestamp_microseconds(this);
        let mut handle: usize = 0;
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).recording.base,
            MEMORY_ORDER_ACQUIRE,
        ) {
            let trace_object = TraceBufferRingBuffer::add_trace_event(
                (*this).trace_buffer.arrow() as *mut TraceBufferRingBuffer,
                &raw mut handle,
            );
            if !trace_object.is_null() {
                {
                    let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
                    TraceObject::initialize(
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

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_trace_event_duration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
        let now_us = Self::current_timestamp_microseconds(this);
        let cpu_now_us = Self::current_cpu_timestamp_microseconds(this);
        let trace_object = TraceBufferRingBuffer::get_event_by_handle(
            (*this).trace_buffer.arrow() as *mut TraceBufferRingBuffer,
            handle,
        );
        if trace_object.is_null() {
            return;
        }
        TraceObject::update_duration(trace_object, now_us, cpu_now_us);
    }

    pub unsafe fn get_category_group_name(category_group_enabled: *const u8) -> *const i8 {
        // Calculate the index of the category group by finding
        // category_group_enabled in g_category_group_enabled array.
        let category_begin = G_CATEGORY_GROUP_ENABLED.p() as *mut u8 as usize;
        let category_ptr = category_group_enabled as usize;
        // Check for out of bounds category pointers.
        let category_index = category_ptr.wrapping_sub(category_begin);
        *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(category_index)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_tracing(this: *mut Self, trace_config: *mut TraceConfig) {
        unique_ptr::<TraceConfig, default_delete<TraceConfig>>::reset::<()>(
            &raw mut (*this).trace_config,
            trace_config,
        );
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).recording.base,
            true,
            MEMORY_ORDER_RELEASE,
        );
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            Self::update_category_group_enabled_flags(this);
            UnorderedSetTraceStateObserver::assign(&raw mut observers_copy, &raw const (*this).observers);
        }
        let mut begin = UnorderedSetTraceStateObserver::begin_mut(&raw mut observers_copy);
        let end = UnorderedSetTraceStateObserver::end_mut(&raw mut observers_copy);
        while ne_hash_const_iterator::<*mut TraceStateObserver, *mut TraceStateObserver>(begin, end) {
            let o = *begin.deref();
            TraceStateObserver::on_trace_enabled(o);
            __hash_const_iterator::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::inc(
                &raw mut begin,
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stop_tracing(this: *mut Self) {
        let mut expected = true;
        if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &raw mut (*this).recording.base,
            &raw mut expected,
            false,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        Self::update_category_group_enabled_flags(this);
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            UnorderedSetTraceStateObserver::assign(&raw mut observers_copy, &raw const (*this).observers);
        }
        let mut begin = UnorderedSetTraceStateObserver::begin_mut(&raw mut observers_copy);
        let end = UnorderedSetTraceStateObserver::end_mut(&raw mut observers_copy);
        while ne_hash_const_iterator::<*mut TraceStateObserver, *mut TraceStateObserver>(begin, end) {
            let o = *begin.deref();
            TraceStateObserver::on_trace_disabled(o);
            __hash_const_iterator::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::inc(
                &raw mut begin,
            );
        }
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            TraceBufferRingBuffer::flush((*this).trace_buffer.arrow() as *mut TraceBufferRingBuffer);
        }
    }

    pub unsafe fn update_category_group_enabled_flag(this: *mut Self, category_index: usize) {
        let mut enabled_flag: u8 = 0;
        let category_group = *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(category_index);
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).recording.base,
            MEMORY_ORDER_ACQUIRE,
        ) && TraceConfig::is_category_group_enabled((*this).trace_config.arrow(), category_group)
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        // TODO(fmeawad): EventCallback and ETW modes are not yet supported in V8.
        // TODO(primiano): this is a temporary workaround for catapult:#2341,
        // to guarantee that metadata events are always added even if the category
        // filter is "-*". See crbug.com/618054 for more details and long-term fix.
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).recording.base,
            MEMORY_ORDER_ACQUIRE,
        ) && strcmp(category_group, c"__metadata".as_ptr()) == 0
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        relaxed_store_i8((G_CATEGORY_GROUP_ENABLED.p() as *mut u8).add(category_index) as *mut i8, enabled_flag as i8);
    }

    pub unsafe fn update_category_group_enabled_flags(this: *mut Self) {
        let category_index = acquire_load_isize(G_CATEGORY_INDEX.p()) as usize;
        for i in 0..category_index {
            Self::update_category_group_enabled_flag(this, i);
        }
    }

    /// v8::TracingController implementation.
    pub unsafe fn get_category_group_enabled(this: *mut Self, category_group: *const i8) -> *const u8 {
        // Check that category group does not contain double quote
        // The g_category_groups is append only, avoid using a lock for the fast path.
        let mut category_index = acquire_load_isize(G_CATEGORY_INDEX.p()) as usize;
        // Search for pre-existing category group.
        for i in 0..category_index {
            if strcmp(*(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i), category_group) == 0 {
                return (G_CATEGORY_GROUP_ENABLED.p() as *mut u8).add(i);
            }
        }
        // Slow path. Grab the lock.
        let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
        // Check the list again with lock in hand.
        category_index = acquire_load_isize(G_CATEGORY_INDEX.p()) as usize;
        for i in 0..category_index {
            if strcmp(*(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i), category_group) == 0 {
                return (G_CATEGORY_GROUP_ENABLED.p() as *mut u8).add(i);
            }
        }
        // Create a new category group.
        // Check that there is a slot for the new category_group.
        let category_group_enabled: *mut u8;
        if category_index < MAX_CATEGORY_GROUPS {
            // Don't hold on to the category_group pointer, so that we can create
            // category groups with strings not known at compile time (this is
            // required by SetWatchEvent).
            let new_group = strdup(category_group) as *const i8;
            *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(category_index) = new_group;
            // Note that if both included and excluded patterns in the
            // TraceConfig are empty, we exclude nothing,
            // thereby enabling this category group.
            Self::update_category_group_enabled_flag(this, category_index);
            category_group_enabled = (G_CATEGORY_GROUP_ENABLED.p() as *mut u8).add(category_index);
            // Update the max index now.
            release_store_isize(G_CATEGORY_INDEX.p(), (category_index + 1) as isize);
        } else {
            category_group_enabled = &raw mut (*G_CATEGORY_GROUP_ENABLED.p())[G_CATEGORY_CATEGORIES_EXHAUSTED as usize];
        }
        category_group_enabled
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_trace_state_observer(this: *mut Self, observer: *mut TraceStateObserver) {
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            UnorderedSetTraceStateObserver::insert_copy(&raw mut (*this).observers, &raw const observer);
            if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                &raw const (*this).recording.base,
                MEMORY_ORDER_ACQUIRE,
            ) {
                return;
            }
        }
        // Fire the observer if recording is already in progress.
        TraceStateObserver::on_trace_enabled(observer);
    }

    pub unsafe fn remove_trace_state_observer(this: *mut Self, observer: *mut TraceStateObserver) {
        let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
        UnorderedSetTraceStateObserver::erase_k(&raw mut (*this).observers, &raw const observer);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/tracing_controller.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
