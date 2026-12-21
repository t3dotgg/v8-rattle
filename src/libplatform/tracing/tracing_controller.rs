// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/tracing-controller.cc

use crate::imports::{strcmp, strdup};
use crate::include::v8_platform;
use crate::include::libplatform::v8_tracing::{TRACING_CONTROLLER_VTABLE, TraceBuffer, TraceConfig, TracingController};
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver};
use crate::lib::atomic::{
    AtomicBaseFalse, AtomicBool, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELEASE, MEMORY_ORDER_SEQ_CST,
    __cxx_atomic_base_impl,
};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::unordered_set::UnorderedSetTraceStateObserver;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_store_i8, release_store_isize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::{ThreadTicks, TimeTicks};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;
#[cfg(feature = "dchecks")]
use crate::{lib::string::strchr_str};

pub const MAX_CATEGORY_GROUPS: usize = 200;

/// Parallel arrays g_category_groups and g_category_group_enabled are separate
/// so that a pointer to a member of g_category_group_enabled can be easily
/// converted to an index into g_category_groups. This allows macros to deal
/// only with char enabled pointers from g_category_group_enabled, and we can
/// convert internally to determine the category name from the char enabled
/// pointer.
pub static G_CATEGORY_GROUPS: rt::Global<[Ptr<i8>; MAX_CATEGORY_GROUPS]> = rt::Global::new(rt::filled(
    [
        Ptr::new(c"toplevel".as_ptr()),
        Ptr::new(c"tracing categories exhausted; must increase kMaxCategoryGroups".as_ptr()),
        Ptr::new(c"__metadata".as_ptr()),
    ],
    Ptr::<i8>::null(),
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
    pub unsafe fn construct(&self) {
        *self.p().cast::<v8_platform::TracingController>().m() = v8_platform::TracingController::new();
        self.m().vptr = Ptr::new(rt::table!(TRACING_CONTROLLER_VTABLE));
        self.m().mutex = unique_ptr::<Mutex, default_delete<Mutex>>::new();
        self.m().trace_config = unique_ptr::<TraceConfig, default_delete<TraceConfig>>::new();
        self.m().recording = AtomicBool::from_value(false);
        self.m().observers = UnorderedSetTraceStateObserver::new();
        self.m().trace_buffer = unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::new();
        self.mutex.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<Mutex>()).cast::<Mutex>();
            p.construct();
            p
        });
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRACING_CONTROLLER_VTABLE));
        {
            self.stop_tracing();
            // Free memory for category group names allocated via strdup.
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            let mut i = (*G_CATEGORY_INDEX.p()).wrapping_sub(1) as usize;
            while i >= G_NUM_BUILTIN_CATEGORIES as usize {
                let group = *G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(i);
                *G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(i).m() = Ptr::null();
                rt::free(group.cast::<rt::c_void>());
                i -= 1;
            }
            *G_CATEGORY_INDEX.p().m() = G_NUM_BUILTIN_CATEGORIES as isize;
        }
        self.trace_buffer.destroy::<(), (), (), ()>();
        self.observers.destroy();
        self.trace_config.destroy::<(), (), (), ()>();
        self.mutex.destroy::<(), (), (), ()>();
        v8_platform::TracingController::destroy(self);
    }

    /// Takes ownership of |trace_buffer|.
    pub unsafe fn initialize(&self, trace_buffer: Ptr<TraceBuffer>) {
        self.trace_buffer.reset::<(), (), (), ()>(trace_buffer);
    }

    pub unsafe fn current_timestamp_microseconds(&self) -> isize { TimeTicks::now().to_internal_value() }

    pub unsafe fn current_cpu_timestamp_microseconds(&self) -> isize { ThreadTicks::now().to_internal_value() }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        let now_us = self.current_timestamp_microseconds();
        self.add_trace_event_with_timestamp(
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
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        let cpu_now_us = self.current_cpu_timestamp_microseconds();
        let mut handle: usize = 0;
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE) {
            let trace_object = self.trace_buffer.arrow().cast::<TraceBufferRingBuffer>().add_trace_event(handle.p());
            if !trace_object.is_null() {
                let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
                trace_object.initialize(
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
        handle
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_trace_event_duration(&self, category_enabled_flag: Ptr<u8>, name: Ptr<i8>, handle: usize) {
        let now_us = self.current_timestamp_microseconds();
        let cpu_now_us = self.current_cpu_timestamp_microseconds();
        let trace_object = self.trace_buffer.arrow().cast::<TraceBufferRingBuffer>().get_event_by_handle(handle);
        if trace_object.is_null() {
            return;
        }
        trace_object.update_duration(now_us, cpu_now_us);
    }

    pub unsafe fn get_category_group_name(category_group_enabled: Ptr<u8>) -> Ptr<i8> {
        // Calculate the index of the category group by finding
        // category_group_enabled in g_category_group_enabled array.
        let category_begin = G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().raw() as usize;
        let category_ptr = category_group_enabled.raw() as usize;
        // Check for out of bounds category pointers.
        rt::dcheck!(
            category_ptr >= category_begin
                && category_ptr < G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(MAX_CATEGORY_GROUPS).raw() as usize
        );
        let category_index = category_ptr.wrapping_sub(category_begin);
        *G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(category_index)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn start_tracing(&self, trace_config: Ptr<TraceConfig>) {
        self.trace_config.reset::<(), (), (), ()>(trace_config);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.recording, true, MEMORY_ORDER_RELEASE);
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            self.update_category_group_enabled_flags();
            observers_copy.assign(self.observers.p());
        }
        let begin = observers_copy.begin_mut();
        let end = observers_copy.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let o = *begin.deref();
            o.on_trace_enabled();
            begin.inc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn stop_tracing(&self) {
        let mut expected = true;
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &self.recording,
            expected.p(),
            false,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        self.update_category_group_enabled_flags();
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            observers_copy.assign(self.observers.p());
        }
        let begin = observers_copy.begin_mut();
        let end = observers_copy.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let o = *begin.deref();
            o.on_trace_disabled();
            begin.inc();
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
        // DCHECK(trace_buffer);
        self.trace_buffer.arrow().cast::<TraceBufferRingBuffer>().flush();
    }

    pub unsafe fn update_category_group_enabled_flag(&self, category_index: usize) {
        let mut enabled_flag: u8 = 0;
        let category_group = *G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(category_index);
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE)
            && self.trace_config.is_category_group_enabled(category_group)
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        // TODO(fmeawad): EventCallback and ETW modes are not yet supported in V8.
        // TODO(primiano): this is a temporary workaround for catapult:#2341,
        // to guarantee that metadata events are always added even if the category
        // filter is "-*". See crbug.com/618054 for more details and long-term fix.
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE)
            && strcmp(category_group.raw(), c"__metadata".as_ptr()) == 0
        {
            enabled_flag |= Self::ENABLED_FOR_RECORDING as u8;
        }
        relaxed_store_i8(
            G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(category_index).raw() as *mut i8,
            enabled_flag as i8,
        );
    }

    pub unsafe fn update_category_group_enabled_flags(&self) {
        let category_index = acquire_load_isize(G_CATEGORY_INDEX.p().raw()) as usize;
        for i in 0..category_index {
            self.update_category_group_enabled_flag(i);
        }
    }

    /// v8::TracingController implementation.
    pub unsafe fn get_category_group_enabled(&self, category_group: Ptr<i8>) -> Ptr<u8> {
        // Check that category group does not contain double quote
        rt::dcheck!(strchr_str(category_group, b'"' as i32).is_null());
        // The g_category_groups is append only, avoid using a lock for the fast path.
        let mut category_index = acquire_load_isize(G_CATEGORY_INDEX.p().raw()) as usize;
        // Search for pre-existing category group.
        for i in 0..category_index {
            if strcmp((*G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(i)).raw(), category_group.raw()) == 0 {
                return G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(i);
            }
        }
        // Slow path. Grab the lock.
        let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
        // Check the list again with lock in hand.
        category_index = acquire_load_isize(G_CATEGORY_INDEX.p().raw()) as usize;
        for i in 0..category_index {
            if strcmp((*G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(i)).raw(), category_group.raw()) == 0 {
                return G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(i);
            }
        }
        // Create a new category group.
        // Check that there is a slot for the new category_group.
        rt::dcheck!(category_index < MAX_CATEGORY_GROUPS);
        let category_group_enabled: Ptr<u8>;
        if category_index < MAX_CATEGORY_GROUPS {
            // Don't hold on to the category_group pointer, so that we can create
            // category groups with strings not known at compile time (this is
            // required by SetWatchEvent).
            let new_group = Ptr::new(strdup(category_group.raw()));
            *G_CATEGORY_GROUPS.p().cast::<Ptr<i8>>().add(category_index).m() = new_group;
            rt::dcheck!(*G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(category_index) == 0);
            // Note that if both included and excluded patterns in the
            // TraceConfig are empty, we exclude nothing,
            // thereby enabling this category group.
            self.update_category_group_enabled_flag(category_index);
            category_group_enabled = G_CATEGORY_GROUP_ENABLED.p().cast::<u8>().add(category_index);
            // Update the max index now.
            release_store_isize(G_CATEGORY_INDEX.p().raw(), (category_index + 1) as isize);
        } else {
            category_group_enabled = G_CATEGORY_GROUP_ENABLED.p()[G_CATEGORY_CATEGORIES_EXHAUSTED as usize].p();
        }
        category_group_enabled
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn add_trace_state_observer(&self, observer: Ptr<TraceStateObserver>) {
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            self.observers.insert_copy(observer.p());
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE) {
                return;
            }
        }
        // Fire the observer if recording is already in progress.
        observer.on_trace_enabled();
    }

    pub unsafe fn remove_trace_state_observer(&self, observer: Ptr<TraceStateObserver>) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
        // DCHECK(observers.find(observer) != observers.end());
        self.observers.erase_value(observer.p());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/tracing_controller.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
