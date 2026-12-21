// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.cc, src/objects/managed.h
// What libv8.so has in another form than src/objects/managed.rs, or alone.

use super::*;
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedWrapper {
    pub type_id: ManagedTypeId,
    pub estimated_size: usize,
    pub shared_ptr_ptr: Ptr<rt::c_void>,
    pub destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub isolate: Ptr<Isolate>,
    pub isolate_alive_token: shared_ptr<bool>,
}

impl CppGCManagedWrapper {
    #[inline]
    pub unsafe fn construct(
        &self,
        type_id: ManagedTypeId,
        estimated_size: usize,
        shared_ptr_ptr: Ptr<rt::c_void>,
        destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        mut isolate_alive_token: shared_ptr<bool>,
    ) {
        let _isolate_alive_token = rt::guard(isolate_alive_token.p());
        self.m().type_id = type_id;
        self.m().estimated_size = estimated_size;
        self.m().shared_ptr_ptr = shared_ptr_ptr;
        self.m().destructor = destructor;
        self.m().isolate = isolate;
        self.m().isolate_alive_token = shared_ptr::new_move(isolate_alive_token.p());
        if self.estimated_size > 0 && !self.isolate.is_null() {
            self.type_id.p().cast::<ExternalMemoryAccounter>().increase(self.isolate, self.estimated_size);
        }
    }
}

impl CppGCManaged<BackingStore> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<BackingStore>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<BackingStore>>()).cast::<shared_ptr<BackingStore>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_BACKING_STORE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_backing_store),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<BackingStore>, CppGCManagedBase, _, Tagged<CppGCManaged<BackingStore>>>(raw),
            isolate,
        )
    }
}

/// Implements a doubly-linked lists of destructors for the isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtrDestructor {
    pub base: ManagedResource,
    /// Estimated size of external memory associated with the managed object.
    /// This is used to adjust the garbage collector's heuristics upon
    /// allocation and deallocation of a managed object.
    pub estimated_size: usize,
    pub prev: Ptr<ManagedPtrDestructor>,
    pub next: Ptr<ManagedPtrDestructor>,
    pub shared_ptr_ptr: Ptr<rt::c_void>,
    pub destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub shared: SharedFlag,
    pub global_handle_location: Ptr<usize>,
}

impl ManagedPtrDestructor {
    #[inline]
    pub unsafe fn new(
        estimated_size: usize,
        shared_ptr_ptr: Ptr<rt::c_void>,
        destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        shared: SharedFlag,
    ) -> Self {
        Self {
            base: ManagedResource::new(),
            estimated_size,
            prev: Ptr::null(),
            next: Ptr::null(),
            shared_ptr_ptr,
            destructor,
            shared,
            global_handle_location: Ptr::null(),
        }
    }
}

pub unsafe extern "C" fn managed_object_finalizer_c(p0: *const WeakCallbackInfoVoid) {
    managed_object_finalizer(Ptr::new(p0))
}

impl Managed<BreakIterator> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BreakIterator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<BreakIterator>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BreakIterator>>()).cast::<shared_ptr<BreakIterator>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_break_iterator),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<BreakIterator>>>::from_handle(cast::<
            Managed<BreakIterator>,
            Foreign,
            _,
            Handle_2<Managed<BreakIterator>>,
        >(isolate.factory().new_foreign::<{
            ICU_BREAK_ITERATOR_TAG
        }>(
            destructor.raw() as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<Collator> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Collator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Collator>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Collator>>()).cast::<shared_ptr<Collator>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_collator),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<Collator>>>::from_handle(cast::<
            Managed<Collator>,
            Foreign,
            _,
            Handle_2<Managed<Collator>>,
        >(
            isolate.factory().new_foreign::<{ ICU_COLLATOR_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<ListFormatter> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<ListFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<ListFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<ListFormatter>>()).cast::<shared_ptr<ListFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_list_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<ListFormatter>>>::from_handle(cast::<
            Managed<ListFormatter>,
            Foreign,
            _,
            Handle_2<Managed<ListFormatter>>,
        >(isolate.factory().new_foreign::<{
            ICU_LIST_FORMATTER_TAG
        }>(
            destructor.raw() as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<Locale> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Locale>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Locale>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Locale>>()).cast::<shared_ptr<Locale>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_locale),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle =
            <DirectHandle<Managed<Locale>>>::from_handle(
                cast::<Managed<Locale>, Foreign, _, Handle_2<Managed<Locale>>>(
                    isolate.factory().new_foreign::<{ ICU_LOCALE_TAG }>(destructor.raw() as usize, allocation_type),
                ),
            );
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<RelativeDateTimeFormatter> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<RelativeDateTimeFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<RelativeDateTimeFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<RelativeDateTimeFormatter>>())
                        .cast::<shared_ptr<RelativeDateTimeFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_relative_date_time_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<RelativeDateTimeFormatter>>>::from_handle(cast::<
            Managed<RelativeDateTimeFormatter>,
            Foreign,
            _,
            Handle_2<Managed<RelativeDateTimeFormatter>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_RELATIVE_DATE_TIME_FORMATTER_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<SimpleDateFormat> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<SimpleDateFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<SimpleDateFormat>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<SimpleDateFormat>>()).cast::<shared_ptr<SimpleDateFormat>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_simple_date_format),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<SimpleDateFormat>>>::from_handle(cast::<
            Managed<SimpleDateFormat>,
            Foreign,
            _,
            Handle_2<Managed<SimpleDateFormat>>,
        >(
            isolate.factory().new_foreign::<{ ICU_SIMPLE_DATE_FORMAT_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<LocalizedNumberFormatter> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<LocalizedNumberFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<LocalizedNumberFormatter>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<LocalizedNumberFormatter>>())
                        .cast::<shared_ptr<LocalizedNumberFormatter>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_localized_number_formatter),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<LocalizedNumberFormatter>>>::from_handle(cast::<
            Managed<LocalizedNumberFormatter>,
            Foreign,
            _,
            Handle_2<Managed<LocalizedNumberFormatter>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_LOCALIZED_NUMBER_FORMATTER_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

pub unsafe extern "C" fn destructor_c_break_iterator(p0: *mut rt::c_void) { destructor::<BreakIterator>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_collator(p0: *mut rt::c_void) { destructor::<Collator>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_date_interval_format(p0: *mut rt::c_void) {
    destructor::<DateIntervalFormat>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_list_formatter(p0: *mut rt::c_void) { destructor::<ListFormatter>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_locale(p0: *mut rt::c_void) { destructor::<Locale>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_relative_date_time_formatter(p0: *mut rt::c_void) {
    destructor::<RelativeDateTimeFormatter>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_simple_date_format(p0: *mut rt::c_void) {
    destructor::<SimpleDateFormat>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_localized_number_formatter(p0: *mut rt::c_void) {
    destructor::<LocalizedNumberFormatter>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_duration(p0: *mut rt::c_void) { destructor::<Duration>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_instant(p0: *mut rt::c_void) { destructor::<Instant>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_plain_date(p0: *mut rt::c_void) { destructor::<PlainDate>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_plain_date_time(p0: *mut rt::c_void) { destructor::<PlainDateTime>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_plain_month_day(p0: *mut rt::c_void) { destructor::<PlainMonthDay>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_plain_time(p0: *mut rt::c_void) { destructor::<PlainTime>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_plain_year_month(p0: *mut rt::c_void) {
    destructor::<PlainYearMonth>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_zoned_date_time(p0: *mut rt::c_void) { destructor::<ZonedDateTime>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_wasm_streaming(p0: *mut rt::c_void) { destructor::<WasmStreaming>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_code_cache_for_testing(p0: *mut rt::c_void) {
    destructor::<CodeCacheForTesting>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_backing_store(p0: *mut rt::c_void) { destructor::<BackingStore>(Ptr::new(p0)) }

pub unsafe extern "C" fn destructor_c_display_names_internal(p0: *mut rt::c_void) {
    destructor::<DisplayNamesInternal>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_futex_managed_object_wait_list(p0: *mut rt::c_void) {
    destructor::<FutexManagedObjectWaitList>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_icu_break_iterator_with_text(p0: *mut rt::c_void) {
    destructor::<IcuBreakIteratorWithText>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_plural_rules_internal(p0: *mut rt::c_void) {
    destructor::<PluralRulesInternal>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_wasm_dispatch_table_data(p0: *mut rt::c_void) {
    destructor::<WasmDispatchTableData>(Ptr::new(p0))
}

pub unsafe extern "C" fn destructor_c_native_module(p0: *mut rt::c_void) { destructor::<NativeModule>(Ptr::new(p0)) }

impl Managed<DateIntervalFormat> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DateIntervalFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<DateIntervalFormat>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DateIntervalFormat>>())
                        .cast::<shared_ptr<DateIntervalFormat>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_date_interval_format),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<DateIntervalFormat>>>::from_handle(cast::<
            Managed<DateIntervalFormat>,
            Foreign,
            _,
            Handle_2<Managed<DateIntervalFormat>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ ICU_DATE_INTERVAL_FORMAT_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl Managed<FutexManagedObjectWaitList> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<FutexManagedObjectWaitList>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<FutexManagedObjectWaitList>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<FutexManagedObjectWaitList>>())
                        .cast::<shared_ptr<FutexManagedObjectWaitList>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_futex_managed_object_wait_list),
                shared,
            ),
        );
        destructor
            .base
            .p()
            .cast::<ExternalMemoryAccounter>()
            .increase((if *shared.to_ref() { isolate.shared_space_isolate() } else { isolate }).cast(), estimated_size);
        let handle = <DirectHandle<Managed<FutexManagedObjectWaitList>>>::from_handle(cast::<
            Managed<FutexManagedObjectWaitList>,
            Foreign,
            _,
            Handle_2<Managed<FutexManagedObjectWaitList>>,
        >(
            isolate
                .factory()
                .new_foreign::<{ WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG }>(destructor.raw() as usize, allocation_type),
        ));
        let global_handle = Handle::<Object>::from_handle(isolate.global_handles().create(handle.deref()));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl TrustedManaged<BackingStore> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
    ) -> DirectHandle<TrustedManaged<BackingStore>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BackingStore>>()).cast::<shared_ptr<BackingStore>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_backing_store),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<BackingStore>>>::from_handle(trusted_cast::<
            TrustedManaged<BackingStore>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<BackingStore>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate.global_handles().create_object(cast::<Object, TrustedManaged<BackingStore>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl TrustedManaged<WasmDispatchTableData> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmDispatchTableData>,
    ) -> DirectHandle<TrustedManaged<WasmDispatchTableData>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WasmDispatchTableData>>())
                        .cast::<shared_ptr<WasmDispatchTableData>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_wasm_dispatch_table_data),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<WasmDispatchTableData>>>::from_handle(trusted_cast::<
            TrustedManaged<WasmDispatchTableData>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<WasmDispatchTableData>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate
                .global_handles()
                .create_object(cast::<Object, TrustedManaged<WasmDispatchTableData>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl TrustedManaged<NativeModule> {
    pub unsafe fn from(
        isolate: Ptr<isolate::Isolate>,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
    ) -> DirectHandle<TrustedManaged<NativeModule>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()).cast::<ManagedPtrDestructor>(),
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<NativeModule>>()).cast::<shared_ptr<NativeModule>>(),
                    shared_ptr::new_move(shared_ptr.p()),
                )
                .cast(),
                Some(destructor_c_native_module),
                SharedFlag::new(false),
            ),
        );
        destructor.base.p().cast::<ExternalMemoryAccounter>().increase(isolate.cast(), estimated_size);
        let handle = <DirectHandle<TrustedManaged<NativeModule>>>::from_handle(trusted_cast::<
            TrustedManaged<NativeModule>,
            TrustedForeign,
            _,
            Handle_2<TrustedManaged<NativeModule>>,
        >(
            isolate.factory().new_trusted_foreign(destructor.raw() as usize),
        ));
        let global_handle =
            isolate.global_handles().create_object(cast::<Object, TrustedManaged<NativeModule>, _, _>(handle.deref()));
        destructor.m().global_handle_location = global_handle.location();
        GlobalHandles::make_weak_usize(
            destructor.global_handle_location,
            destructor.cast(),
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate.register_managed_ptr_destructor(destructor);
        handle
    }
}

impl CppGCManaged<Duration> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Duration>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<Duration>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Duration>>()).cast::<shared_ptr<Duration>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_2_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_duration),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<Duration>, CppGCManagedBase, _, Tagged<CppGCManaged<Duration>>>(raw), isolate)
    }
}

impl CppGCManaged<Instant> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Instant>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<Instant>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Instant>>()).cast::<shared_ptr<Instant>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_instant),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<Instant>, CppGCManagedBase, _, Tagged<CppGCManaged<Instant>>>(raw), isolate)
    }
}

impl CppGCManaged<PlainDate> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDate>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainDate>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDate>>()).cast::<shared_ptr<PlainDate>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_3_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plain_date),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<PlainDate>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainDate>>>(raw), isolate)
    }
}

impl CppGCManaged<PlainDateTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDateTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainDateTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDateTime>>()).cast::<shared_ptr<PlainDateTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_4_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plain_date_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainDateTime>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainDateTime>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PlainMonthDay> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainMonthDay>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainMonthDay>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainMonthDay>>()).cast::<shared_ptr<PlainMonthDay>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_5_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plain_month_day),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainMonthDay>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainMonthDay>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PlainTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainTime>>()).cast::<shared_ptr<PlainTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_6_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plain_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(cast::<CppGCManaged<PlainTime>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainTime>>>(raw), isolate)
    }
}

impl CppGCManaged<PlainYearMonth> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainYearMonth>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PlainYearMonth>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainYearMonth>>()).cast::<shared_ptr<PlainYearMonth>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_7_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plain_year_month),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PlainYearMonth>, CppGCManagedBase, _, Tagged<CppGCManaged<PlainYearMonth>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<ZonedDateTime> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ZonedDateTime>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<ZonedDateTime>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ZonedDateTime>>()).cast::<shared_ptr<ZonedDateTime>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_8_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_zoned_date_time),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<ZonedDateTime>, CppGCManagedBase, _, Tagged<CppGCManaged<ZonedDateTime>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<WasmStreaming> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmStreaming>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<WasmStreaming>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<WasmStreaming>>()).cast::<shared_ptr<WasmStreaming>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_WASM_STREAMING_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_wasm_streaming),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<WasmStreaming>, CppGCManagedBase, _, Tagged<CppGCManaged<WasmStreaming>>>(raw),
            isolate,
        )
    }
}

impl CppGCManaged<CodeCacheForTesting> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<CodeCacheForTesting>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<CodeCacheForTesting>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<CodeCacheForTesting>>()).cast::<shared_ptr<CodeCacheForTesting>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_CODE_CACHE_FOR_TESTING_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_code_cache_for_testing),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<CodeCacheForTesting>, CppGCManagedBase, _, Tagged<CppGCManaged<CodeCacheForTesting>>>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<DisplayNamesInternal> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DisplayNamesInternal>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<DisplayNamesInternal>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DisplayNamesInternal>>()).cast::<shared_ptr<DisplayNamesInternal>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_DISPLAY_NAMES_INTERNAL_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_display_names_internal),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<DisplayNamesInternal>, CppGCManagedBase, _, Tagged<CppGCManaged<DisplayNamesInternal>>>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<IcuBreakIteratorWithText> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<IcuBreakIteratorWithText>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<IcuBreakIteratorWithText>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<IcuBreakIteratorWithText>>())
                .cast::<shared_ptr<IcuBreakIteratorWithText>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_ICU_BREAK_ITERATOR_WITH_TEXT_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_icu_break_iterator_with_text),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<
                CppGCManaged<IcuBreakIteratorWithText>,
                CppGCManagedBase,
                _,
                Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PluralRulesInternal> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PluralRulesInternal>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<PluralRulesInternal>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PluralRulesInternal>>()).cast::<shared_ptr<PluralRulesInternal>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_PLURAL_RULES_INTERNAL_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_plural_rules_internal),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<PluralRulesInternal>, CppGCManagedBase, _, Tagged<CppGCManaged<PluralRulesInternal>>>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<NativeModule> {
    pub unsafe fn create(
        isolate: Ptr<isolate::Isolate>,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
        allocation_type: AllocationType,
    ) -> Handle_2<CppGCManaged<NativeModule>> {
        let _shared_ptr = rt::guard(shared_ptr.p());
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<NativeModule>>()).cast::<shared_ptr<NativeModule>>(),
            shared_ptr::new_move(shared_ptr.p()),
        );
        let destructor = make_garbage_collected_shared_ptr(
            isolate.cast::<Isolate>().get_cpp_heap().get_allocation_handle(),
            VALUE_NATIVE_MODULE_STATIC.p(),
            estimated_size.p(),
            shared_ptr_ptr.p(),
            Some(destructor_c_native_module),
            Ptr::to(&mut isolate.cast()),
            Ptr::to(&mut rt::scoped(isolate.cpp_heap_isolate_alive_token()).0),
        );
        let raw = isolate.factory().new_cpp_gc_managed_base(allocation_type).deref();
        raw.write_lazily_initialized_cpp_heap_pointer_field(
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor.raw() as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(raw),
            raw.raw_cpp_heap_pointer_field(offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32),
            destructor.cast(),
        );
        handle(
            cast::<CppGCManaged<NativeModule>, CppGCManagedBase, _, Tagged<CppGCManaged<NativeModule>>>(raw),
            isolate,
        )
    }
}

pub unsafe extern "C" fn managed_object_finalizer_second_pass_c(p0: *const WeakCallbackInfoVoid) {
    managed_object_finalizer_second_pass(Ptr::new(p0))
}

/// Called by the GC in its second pass when a Managed<CppType> is
/// garbage collected.
pub unsafe fn managed_object_finalizer_second_pass(data: Ptr<WeakCallbackInfoVoid>) {
    let destructor = data.get_parameter().cast::<ManagedPtrDestructor>();
    let isolate = data.get_isolate().cast::<isolate::Isolate>();
    isolate.unregister_managed_ptr_destructor(destructor);
    rt::known(destructor.destructor)(destructor.shared_ptr_ptr.raw());
    let accounter_isolate: Ptr<isolate::Isolate> =
        if *destructor.shared.to_ref() { isolate.shared_space_isolate() } else { isolate };
    destructor.base.p().cast::<ExternalMemoryAccounter>().decrease(accounter_isolate.cast(), destructor.estimated_size);
    destructor.zap_external_pointer_table_entry();
    if !destructor.is_null() {
        destructor.destroy();
        Malloced::operator_delete(destructor.cast());
    }
}

pub unsafe fn managed_object_finalizer(data: Ptr<WeakCallbackInfoVoid>) {
    let destructor = data.get_parameter().cast::<ManagedPtrDestructor>();
    GlobalHandles::destroy_with_location(destructor.global_handle_location);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    data.set_second_pass_callback(Some(managed_object_finalizer_second_pass_c));
}
