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
    pub shared_ptr_ptr: *mut rt::c_void,
    pub destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub isolate: *mut Isolate,
    pub isolate_alive_token: shared_ptr<bool>,
}

impl CppGCManagedWrapper {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_id: ManagedTypeId,
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        isolate: *mut Isolate,
        mut isolate_alive_token: shared_ptr<bool>,
    ) {
        let _isolate_alive_token = rt::guard(&raw mut isolate_alive_token);
        (*this).type_id = type_id;
        (*this).estimated_size = estimated_size;
        (*this).shared_ptr_ptr = shared_ptr_ptr;
        (*this).destructor = destructor;
        (*this).isolate = isolate;
        (*this).isolate_alive_token = <shared_ptr<bool>>::new_move(&raw mut isolate_alive_token);
        if (*this).estimated_size > 0 && !(*this).isolate.is_null() {
            ExternalMemoryAccounter::increase(
                &raw mut (*this).type_id as *mut ExternalMemoryAccounter,
                (*this).isolate,
                (*this).estimated_size,
            );
        }
    }
}

impl CppGCManaged<BackingStore> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<BackingStore>>()) as *mut shared_ptr<BackingStore>,
            <shared_ptr<BackingStore>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<BackingStore>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_BACKING_STORE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_backing_store),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<BackingStore>>, CppGCManaged<BackingStore>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<BackingStore>>,
                CppGCManaged<BackingStore>,
                CppGCManagedBase,
            >(raw),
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
    pub prev: *mut ManagedPtrDestructor,
    pub next: *mut ManagedPtrDestructor,
    pub shared_ptr_ptr: *mut rt::c_void,
    pub destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub shared: SharedFlag,
    pub global_handle_location: *mut usize,
}

impl ManagedPtrDestructor {
    #[inline]
    pub unsafe fn new(
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        shared: SharedFlag,
    ) -> Self {
        Self {
            base: ManagedResource::new(),
            estimated_size,
            prev: std::ptr::null_mut::<Self>(),
            next: std::ptr::null_mut::<Self>(),
            shared_ptr_ptr,
            destructor,
            shared,
            global_handle_location: std::ptr::null_mut::<usize>(),
        }
    }
}

pub unsafe extern "C" fn managed_object_finalizer_c(p0: *const WeakCallbackInfoVoid) { managed_object_finalizer(p0) }

pub unsafe extern "C" fn destructor_c_break_iterator(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<BreakIterator>(p0)
}

/// Called by either isolate shutdown or the {managed_object_finalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn destructor_localized_number_formatter<CppType: Copy>(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<CppType>;
    if !shared_ptr_ptr.is_null() {
        <shared_ptr<CppType>>::destroy(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe extern "C" fn destructor_c_collator(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<Collator>(p0)
}

pub unsafe extern "C" fn destructor_c_date_interval_format(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<DateIntervalFormat>(p0)
}

pub unsafe extern "C" fn destructor_c_list_formatter(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<ListFormatter>(p0)
}

pub unsafe extern "C" fn destructor_c_locale(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<Locale>(p0)
}

pub unsafe extern "C" fn destructor_c_relative_date_time_formatter(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<RelativeDateTimeFormatter>(p0)
}

pub unsafe extern "C" fn destructor_c_simple_date_format(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<SimpleDateFormat>(p0)
}

pub unsafe extern "C" fn destructor_c_localized_number_formatter(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<LocalizedNumberFormatter>(p0)
}

pub unsafe extern "C" fn destructor_c_duration(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<Duration>(p0)
}

pub unsafe extern "C" fn destructor_c_instant(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<Instant>(p0)
}

pub unsafe extern "C" fn destructor_c_plain_date(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PlainDate>(p0)
}

pub unsafe extern "C" fn destructor_c_plain_date_time(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PlainDateTime>(p0)
}

pub unsafe extern "C" fn destructor_c_plain_month_day(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PlainMonthDay>(p0)
}

pub unsafe extern "C" fn destructor_c_plain_time(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PlainTime>(p0)
}

pub unsafe extern "C" fn destructor_c_plain_year_month(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PlainYearMonth>(p0)
}

pub unsafe extern "C" fn destructor_c_zoned_date_time(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<ZonedDateTime>(p0)
}

pub unsafe extern "C" fn destructor_c_wasm_streaming(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<WasmStreaming>(p0)
}

pub unsafe extern "C" fn destructor_c_code_cache_for_testing(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<CodeCacheForTesting>(p0)
}

pub unsafe extern "C" fn destructor_c_backing_store(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<BackingStore>(p0)
}

pub unsafe extern "C" fn destructor_c_display_names_internal(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<DisplayNamesInternal>(p0)
}

pub unsafe extern "C" fn destructor_c_futex_managed_object_wait_list(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<FutexManagedObjectWaitList>(p0)
}

pub unsafe extern "C" fn destructor_c_icu_break_iterator_with_text(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<IcuBreakIteratorWithText>(p0)
}

pub unsafe extern "C" fn destructor_c_plural_rules_internal(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<PluralRulesInternal>(p0)
}

pub unsafe extern "C" fn destructor_c_wasm_dispatch_table_data(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<WasmDispatchTableData>(p0)
}

pub unsafe extern "C" fn destructor_c_native_module(p0: *mut rt::c_void) {
    destructor_localized_number_formatter::<NativeModule>(p0)
}

impl Managed<BreakIterator> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BreakIterator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<BreakIterator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BreakIterator>>()) as *mut shared_ptr<BreakIterator>,
                    <shared_ptr<BreakIterator>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_break_iterator),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<BreakIterator>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<BreakIterator>>,
            Managed<BreakIterator>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_BREAK_ITERATOR_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<BreakIterator>>(GlobalHandles::create::<Managed<BreakIterator>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<Collator> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Collator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Collator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Collator>>()) as *mut shared_ptr<Collator>,
                    <shared_ptr<Collator>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_collator),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Collator>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<Collator>>,
                Managed<Collator>,
                Foreign,
            >(Factory::new_foreign::<{ ICU_COLLATOR_TAG }>(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<Collator>>(GlobalHandles::create::<Managed<Collator>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<DateIntervalFormat> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DateIntervalFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<DateIntervalFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DateIntervalFormat>>())
                        as *mut shared_ptr<DateIntervalFormat>,
                    <shared_ptr<DateIntervalFormat>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_date_interval_format),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<DateIntervalFormat>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<DateIntervalFormat>>,
            Managed<DateIntervalFormat>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_DATE_INTERVAL_FORMAT_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle::<Managed<DateIntervalFormat>>(GlobalHandles::create::<
            Managed<DateIntervalFormat>,
        >(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<ListFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<ListFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<ListFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<ListFormatter>>()) as *mut shared_ptr<ListFormatter>,
                    <shared_ptr<ListFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_list_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<ListFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<ListFormatter>>,
            Managed<ListFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_LIST_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<ListFormatter>>(GlobalHandles::create::<Managed<ListFormatter>>(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<Locale> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Locale>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Locale>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Locale>>()) as *mut shared_ptr<Locale>,
                    <shared_ptr<Locale>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_locale),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Locale>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<Locale>>,
                Managed<Locale>,
                Foreign,
            >(Factory::new_foreign::<{ ICU_LOCALE_TAG }>(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle = Handle::<Object>::from_handle::<Managed<Locale>>(GlobalHandles::create::<Managed<Locale>>(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<RelativeDateTimeFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<RelativeDateTimeFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<RelativeDateTimeFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<RelativeDateTimeFormatter>>())
                        as *mut shared_ptr<RelativeDateTimeFormatter>,
                    <shared_ptr<RelativeDateTimeFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_relative_date_time_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<RelativeDateTimeFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<RelativeDateTimeFormatter>>,
            Managed<RelativeDateTimeFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_RELATIVE_DATE_TIME_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<RelativeDateTimeFormatter>>(GlobalHandles::create::<
                Managed<RelativeDateTimeFormatter>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<SimpleDateFormat> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<SimpleDateFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<SimpleDateFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<SimpleDateFormat>>()) as *mut shared_ptr<SimpleDateFormat>,
                    <shared_ptr<SimpleDateFormat>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_simple_date_format),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<SimpleDateFormat>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<SimpleDateFormat>>,
            Managed<SimpleDateFormat>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_SIMPLE_DATE_FORMAT_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle = Handle::<Object>::from_handle::<Managed<SimpleDateFormat>>(GlobalHandles::create::<
            Managed<SimpleDateFormat>,
        >(
            isolate::Isolate::global_handles(isolate),
            handle.deref(),
        ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<LocalizedNumberFormatter> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<LocalizedNumberFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<LocalizedNumberFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<LocalizedNumberFormatter>>())
                        as *mut shared_ptr<LocalizedNumberFormatter>,
                    <shared_ptr<LocalizedNumberFormatter>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_localized_number_formatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<LocalizedNumberFormatter>>::from_handle(cast::<
            Handle<Foreign>,
            Handle<Managed<LocalizedNumberFormatter>>,
            Managed<LocalizedNumberFormatter>,
            Foreign,
        >(Factory::new_foreign::<
            { ICU_LOCALIZED_NUMBER_FORMATTER_TAG },
        >(
            isolate::Isolate::factory(isolate),
            destructor as usize,
            allocation_type,
        )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<LocalizedNumberFormatter>>(GlobalHandles::create::<
                Managed<LocalizedNumberFormatter>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl Managed<FutexManagedObjectWaitList> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<FutexManagedObjectWaitList>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<FutexManagedObjectWaitList>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::new(is_shared_allocation_type(allocation_type));
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<FutexManagedObjectWaitList>>())
                        as *mut shared_ptr<FutexManagedObjectWaitList>,
                    <shared_ptr<FutexManagedObjectWaitList>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_futex_managed_object_wait_list),
                shared,
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool(&raw const shared) {
                isolate::Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<FutexManagedObjectWaitList>>::from_handle(cast::<
                Handle<Foreign>,
                Handle<Managed<FutexManagedObjectWaitList>>,
                Managed<FutexManagedObjectWaitList>,
                Foreign,
            >(Factory::new_foreign::<
                { WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG },
            >(
                isolate::Isolate::factory(isolate),
                destructor as usize,
                allocation_type,
            )));
        let global_handle =
            Handle::<Object>::from_handle::<Managed<FutexManagedObjectWaitList>>(GlobalHandles::create::<
                Managed<FutexManagedObjectWaitList>,
            >(
                isolate::Isolate::global_handles(isolate),
                handle.deref(),
            ));
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::with_allocation(handle.deref().base, allocation_type));
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged<BackingStore> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore>,
    ) -> DirectHandle<TrustedManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BackingStore>>()) as *mut shared_ptr<BackingStore>,
                    <shared_ptr<BackingStore>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_backing_store),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<BackingStore>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<BackingStore>>,
            TrustedManaged<BackingStore>,
            TrustedForeign,
        >(Factory::new_trusted_foreign(
            isolate::Isolate::factory(isolate),
            destructor as usize,
        )));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<Tagged<TrustedManaged<BackingStore>>, TaggedObject, Object, TrustedManaged<BackingStore>>(
                handle.deref(),
            ),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged<WasmDispatchTableData> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmDispatchTableData>,
    ) -> DirectHandle<TrustedManaged<WasmDispatchTableData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WasmDispatchTableData>>())
                        as *mut shared_ptr<WasmDispatchTableData>,
                    <shared_ptr<WasmDispatchTableData>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_wasm_dispatch_table_data),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<WasmDispatchTableData>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<WasmDispatchTableData>>,
            TrustedManaged<WasmDispatchTableData>,
            TrustedForeign,
        >(
            Factory::new_trusted_foreign(isolate::Isolate::factory(isolate), destructor as usize),
        ));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<
                Tagged<TrustedManaged<WasmDispatchTableData>>,
                TaggedObject,
                Object,
                TrustedManaged<WasmDispatchTableData>,
            >(handle.deref()),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged<NativeModule> {
    pub unsafe fn from(
        isolate: *mut isolate::Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
    ) -> DirectHandle<TrustedManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::operator_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<NativeModule>>()) as *mut shared_ptr<NativeModule>,
                    <shared_ptr<NativeModule>>::new_move(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(destructor_c_native_module),
                SharedFlag::new(false),
            ),
        );
        ExternalMemoryAccounter::increase(
            &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
            isolate as *mut Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<NativeModule>>::from_handle(trusted_cast::<
            Handle<TrustedForeign>,
            Handle<TrustedManaged<NativeModule>>,
            TrustedManaged<NativeModule>,
            TrustedForeign,
        >(Factory::new_trusted_foreign(
            isolate::Isolate::factory(isolate),
            destructor as usize,
        )));
        let global_handle = GlobalHandles::create_object(
            isolate::Isolate::global_handles(isolate),
            cast::<Tagged<TrustedManaged<NativeModule>>, TaggedObject, Object, TrustedManaged<NativeModule>>(
                handle.deref(),
            ),
        );
        (*destructor).global_handle_location = global_handle.base.location();
        GlobalHandles::make_weak_usize(
            (*destructor).global_handle_location,
            destructor as *mut rt::c_void,
            Some(managed_object_finalizer_c),
            WeakCallbackType::Parameter,
        );
        isolate::Isolate::register_managed_ptr_destructor(isolate, destructor);
        handle
    }
}

impl CppGCManaged<Duration> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Duration>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Duration>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Duration>>()) as *mut shared_ptr<Duration>,
            <shared_ptr<Duration>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<Duration>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_2_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_duration),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<Duration>>, CppGCManaged<Duration>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<Duration>>, CppGCManaged<Duration>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<Instant> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Instant>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Instant>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Instant>>()) as *mut shared_ptr<Instant>,
            <shared_ptr<Instant>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<Instant>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_instant),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<Instant>>, CppGCManaged<Instant>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<Instant>>, CppGCManaged<Instant>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainDate> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDate>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDate>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDate>>()) as *mut shared_ptr<PlainDate>,
            <shared_ptr<PlainDate>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainDate>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_3_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plain_date),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainDate>>, CppGCManaged<PlainDate>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<PlainDate>>, CppGCManaged<PlainDate>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainDateTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDateTime>>()) as *mut shared_ptr<PlainDateTime>,
            <shared_ptr<PlainDateTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainDateTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_4_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plain_date_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainDateTime>>, CppGCManaged<PlainDateTime>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainDateTime>>,
                CppGCManaged<PlainDateTime>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PlainMonthDay> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainMonthDay>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainMonthDay>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainMonthDay>>()) as *mut shared_ptr<PlainMonthDay>,
            <shared_ptr<PlainMonthDay>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainMonthDay>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_5_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plain_month_day),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainMonthDay>>, CppGCManaged<PlainMonthDay>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainMonthDay>>,
                CppGCManaged<PlainMonthDay>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PlainTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainTime>>()) as *mut shared_ptr<PlainTime>,
            <shared_ptr<PlainTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_6_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plain_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainTime>>, CppGCManaged<PlainTime>>(
            cast::<Tagged<CppGCManagedBase>, Tagged<CppGCManaged<PlainTime>>, CppGCManaged<PlainTime>, CppGCManagedBase>(
                raw,
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainYearMonth> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainYearMonth>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainYearMonth>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainYearMonth>>()) as *mut shared_ptr<PlainYearMonth>,
            <shared_ptr<PlainYearMonth>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PlainYearMonth>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_7_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plain_year_month),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PlainYearMonth>>, CppGCManaged<PlainYearMonth>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PlainYearMonth>>,
                CppGCManaged<PlainYearMonth>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<ZonedDateTime> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ZonedDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ZonedDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ZonedDateTime>>()) as *mut shared_ptr<ZonedDateTime>,
            <shared_ptr<ZonedDateTime>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<ZonedDateTime>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_8_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_zoned_date_time),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<ZonedDateTime>>, CppGCManaged<ZonedDateTime>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<ZonedDateTime>>,
                CppGCManaged<ZonedDateTime>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<WasmStreaming> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmStreaming>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<WasmStreaming>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<WasmStreaming>>()) as *mut shared_ptr<WasmStreaming>,
            <shared_ptr<WasmStreaming>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<WasmStreaming>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_WASM_STREAMING_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_wasm_streaming),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<WasmStreaming>>, CppGCManaged<WasmStreaming>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<WasmStreaming>>,
                CppGCManaged<WasmStreaming>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<CodeCacheForTesting> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<CodeCacheForTesting>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<CodeCacheForTesting>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<CodeCacheForTesting>>()) as *mut shared_ptr<CodeCacheForTesting>,
            <shared_ptr<CodeCacheForTesting>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<CodeCacheForTesting>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_CODE_CACHE_FOR_TESTING_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_code_cache_for_testing),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<CodeCacheForTesting>>, CppGCManaged<CodeCacheForTesting>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<CodeCacheForTesting>>,
                CppGCManaged<CodeCacheForTesting>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<DisplayNamesInternal> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DisplayNamesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DisplayNamesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DisplayNamesInternal>>()) as *mut shared_ptr<DisplayNamesInternal>,
            <shared_ptr<DisplayNamesInternal>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<DisplayNamesInternal>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_DISPLAY_NAMES_INTERNAL_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_display_names_internal),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<DisplayNamesInternal>>, CppGCManaged<DisplayNamesInternal>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<DisplayNamesInternal>>,
                CppGCManaged<DisplayNamesInternal>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<IcuBreakIteratorWithText> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<IcuBreakIteratorWithText>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<IcuBreakIteratorWithText>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<IcuBreakIteratorWithText>>())
                as *mut shared_ptr<IcuBreakIteratorWithText>,
            <shared_ptr<IcuBreakIteratorWithText>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<IcuBreakIteratorWithText>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_ICU_BREAK_ITERATOR_WITH_TEXT_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_icu_break_iterator_with_text),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<IcuBreakIteratorWithText>>, CppGCManaged<IcuBreakIteratorWithText>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<IcuBreakIteratorWithText>>,
                CppGCManaged<IcuBreakIteratorWithText>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<PluralRulesInternal> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PluralRulesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PluralRulesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PluralRulesInternal>>()) as *mut shared_ptr<PluralRulesInternal>,
            <shared_ptr<PluralRulesInternal>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<PluralRulesInternal>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_PLURAL_RULES_INTERNAL_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_plural_rules_internal),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<PluralRulesInternal>>, CppGCManaged<PluralRulesInternal>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<PluralRulesInternal>>,
                CppGCManaged<PluralRulesInternal>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

impl CppGCManaged<NativeModule> {
    pub unsafe fn create(
        isolate: *mut isolate::Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<NativeModule>>()) as *mut shared_ptr<NativeModule>,
            <shared_ptr<NativeModule>>::new_move(&raw mut shared_ptr),
        );
        let destructor = make_garbage_collected_fn::<NativeModule>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate as *const Isolate)),
            VALUE_NATIVE_MODULE_STATIC.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(destructor_c_native_module),
            &mut (isolate as *mut Isolate),
            &mut rt::scoped(isolate::Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw = Factory::new_cpp_gc_managed_base(isolate::Isolate::factory(isolate), allocation_type).deref();
        HeapObject::write_lazily_initialized_cpp_heap_pointer_field(
            raw.arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper),
            IsolateForPointerCompression::new(isolate),
            destructor as usize,
            CPP_GC_MANAGED_TAG,
        );
        WriteBarrier::for_cpp_heap_pointer(
            <TaggedUnion<UnionCppGCManagedBase>>::from_tagged::<CppGCManagedBase>(raw),
            HeapObject::raw_cpp_heap_pointer_field(
                raw.arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle::<Tagged<CppGCManaged<NativeModule>>, CppGCManaged<NativeModule>>(
            cast::<
                Tagged<CppGCManagedBase>,
                Tagged<CppGCManaged<NativeModule>>,
                CppGCManaged<NativeModule>,
                CppGCManagedBase,
            >(raw),
            isolate,
        )
    }
}

pub unsafe extern "C" fn managed_object_finalizer_second_pass_c(p0: *const WeakCallbackInfoVoid) {
    managed_object_finalizer_second_pass(p0)
}

/// Called by the GC in its second pass when a Managed<CppType> is
/// garbage collected.
pub unsafe fn managed_object_finalizer_second_pass(data: *const WeakCallbackInfoVoid) {
    let destructor = WeakCallbackInfoVoid::get_parameter(data) as *mut ManagedPtrDestructor;
    let isolate = WeakCallbackInfoVoid::get_isolate(data) as *mut isolate::Isolate;
    isolate::Isolate::unregister_managed_ptr_destructor(isolate, destructor);
    rt::known((*destructor).destructor)((*destructor).shared_ptr_ptr);
    let accounter_isolate: *mut isolate::Isolate = if *SharedFlag::to_bool(&raw const (*destructor).shared) {
        isolate::Isolate::shared_space_isolate(isolate)
    } else {
        isolate
    };
    ExternalMemoryAccounter::decrease(
        &raw mut (*destructor).base as *mut ExternalMemoryAccounter,
        accounter_isolate as *mut Isolate,
        (*destructor).estimated_size,
    );
    ManagedResource::zap_external_pointer_table_entry(destructor as *mut ManagedResource);
    if !destructor.is_null() {
        ManagedPtrDestructor::destroy(destructor);
        Malloced::operator_delete(destructor as *mut rt::c_void);
    }
}

pub unsafe fn managed_object_finalizer(data: *const WeakCallbackInfoVoid) {
    let destructor = WeakCallbackInfoVoid::get_parameter(data) as *mut ManagedPtrDestructor;
    GlobalHandles::destroy_with_location((*destructor).global_handle_location);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    WeakCallbackInfoVoid::set_second_pass_callback(data, Some(managed_object_finalizer_second_pass_c));
}
