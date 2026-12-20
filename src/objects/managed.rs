// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.cc, src/objects/managed.h

use crate::include::cppgc::allocation::{
    MakeGarbageCollected_07ec, MakeGarbageCollected_1915, MakeGarbageCollected_1e8b, MakeGarbageCollected_3b2b,
    MakeGarbageCollected_4883, MakeGarbageCollected_4abc, MakeGarbageCollected_564e, MakeGarbageCollected_580e,
    MakeGarbageCollected_7b16, MakeGarbageCollected_8617, MakeGarbageCollected_b262, MakeGarbageCollected_d8dd,
    MakeGarbageCollected_e1a6, MakeGarbageCollected_f5b4, MakeGarbageCollected_fc67,
};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::WasmStreaming;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_void, weak_callback_type};
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_BackingStore_908c5, op_eq_Collator, shared_ptr_BreakIterator, shared_ptr_CodeCacheForTesting,
    shared_ptr_Collator, shared_ptr_DateIntervalFormat, shared_ptr_DisplayNamesInternal, shared_ptr_Duration,
    shared_ptr_FutexManagedObjectWaitList, shared_ptr_IcuBreakIteratorWithText, shared_ptr_Instant,
    shared_ptr_ListFormatter, shared_ptr_Locale, shared_ptr_LocalizedNumberFormatter, shared_ptr_NativeModule,
    shared_ptr_PlainDate, shared_ptr_PlainDateTime, shared_ptr_PlainMonthDay, shared_ptr_PlainTime,
    shared_ptr_PlainYearMonth, shared_ptr_PluralRulesInternal, shared_ptr_RelativeDateTimeFormatter,
    shared_ptr_SimpleDateFormat, shared_ptr_WasmDispatchTableData, shared_ptr_WasmStreaming, shared_ptr_ZonedDateTime,
    shared_ptr_bool,
};
use crate::lib::third_party::icu::source::common::unicode::brkiter::BreakIterator;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::dtitvfmt::DateIntervalFormat;
use crate::lib::third_party::icu::source::i18n::unicode::listformatter::ListFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::numberformatter::LocalizedNumberFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::reldatefmt::RelativeDateTimeFormatter;
use crate::lib::third_party::icu::source::i18n::unicode::smpdtfmt::SimpleDateFormat;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, IsSharedAllocationType};
use crate::src::copies::base::logging::CmpEQImpl_ManagedTypeId_ManagedTypeId;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    DirectHandle_0426, DirectHandle_36c7, DirectHandle_42c9, DirectHandle_Managed_BreakIterator,
    DirectHandle_Managed_Collator, DirectHandle_Managed_DateIntervalFormat, DirectHandle_Managed_ListFormatter,
    DirectHandle_Managed_Locale, DirectHandle_Managed_LocalizedNumberFormatter, DirectHandle_Managed_SimpleDateFormat,
    DirectHandle_TrustedManaged_BackingStore, DirectHandle_TrustedManaged_NativeModule, Handle_25ad, Handle_4be2,
    Handle_CppGCManaged_BackingStore, Handle_CppGCManaged_CodeCacheForTesting, Handle_CppGCManaged_Duration,
    Handle_CppGCManaged_Instant, Handle_CppGCManaged_NativeModule, Handle_CppGCManaged_PlainDate,
    Handle_CppGCManaged_PlainDateTime, Handle_CppGCManaged_PlainMonthDay, Handle_CppGCManaged_PlainTime,
    Handle_CppGCManaged_PlainYearMonth, Handle_CppGCManaged_PluralRulesInternal, Handle_CppGCManaged_WasmStreaming,
    Handle_CppGCManaged_ZonedDateTime, Handle_Object, handle_CppGCManaged_BackingStore,
    handle_CppGCManaged_CodeCacheForTesting, handle_CppGCManaged_Duration, handle_CppGCManaged_Instant,
    handle_CppGCManaged_NativeModule, handle_CppGCManaged_PlainDate, handle_CppGCManaged_PlainDateTime,
    handle_CppGCManaged_PlainMonthDay, handle_CppGCManaged_PlainTime, handle_CppGCManaged_PlainYearMonth,
    handle_CppGCManaged_PluralRulesInternal, handle_CppGCManaged_WasmStreaming, handle_CppGCManaged_ZonedDateTime,
    handle_d90a, handle_fa76,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    Cast_070f, Cast_09bd, Cast_1490, Cast_1c1e, Cast_273b, Cast_29e5, Cast_34cb, Cast_36e3, Cast_38eb, Cast_3d2d,
    Cast_43e9, Cast_6237, Cast_6bf7, Cast_909c, Cast_93b2, Cast_97be, Cast_9bc9, Cast_Managed_Collator_Foreign_Handle,
    Cast_Managed_Locale_Foreign_Handle, Cast_Object_377b, Cast_Object_7af2, Cast_Object_e709, Cast_c3bd, Cast_c72d,
    Cast_d6bf, Cast_db8b, Cast_de94, TrustedCast_5b5f, TrustedCast_d49e, TrustedCast_f93c,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_temporal_objects::{
    TypeIdForManaged_Duration, TypeIdForManaged_Duration_value_, TypeIdForManaged_Instant,
    TypeIdForManaged_Instant_value_, TypeIdForManaged_PlainDate, TypeIdForManaged_PlainDateTime,
    TypeIdForManaged_PlainDateTime_value_, TypeIdForManaged_PlainDate_value_, TypeIdForManaged_PlainMonthDay,
    TypeIdForManaged_PlainMonthDay_value_, TypeIdForManaged_PlainTime, TypeIdForManaged_PlainTime_value_,
    TypeIdForManaged_PlainYearMonth, TypeIdForManaged_PlainYearMonth_value_, TypeIdForManaged_ZonedDateTime,
    TypeIdForManaged_ZonedDateTime_value_,
};
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;
use crate::src::objects::tagged::{Tagged_CppGCManagedBase, Tagged_ea67};
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable_ManagedResource;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use std::mem::offset_of;

// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_BreakIterator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_BreakIterator;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_BreakIterator::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Collator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_Collator;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_Collator::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DateIntervalFormat(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_DateIntervalFormat;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_DateIntervalFormat::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ListFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_ListFormatter;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_ListFormatter::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Locale(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_Locale;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_Locale::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_RelativeDateTimeFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_RelativeDateTimeFormatter;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_RelativeDateTimeFormatter::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_SimpleDateFormat(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_SimpleDateFormat;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_SimpleDateFormat::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_LocalizedNumberFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_LocalizedNumberFormatter;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_LocalizedNumberFormatter::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Duration(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_Duration;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_Duration::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Instant(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_Instant;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_Instant::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainDate(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PlainDate;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PlainDate::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainDateTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PlainDateTime;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PlainDateTime::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainMonthDay(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PlainMonthDay;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PlainMonthDay::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PlainTime;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PlainTime::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainYearMonth(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PlainYearMonth;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PlainYearMonth::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ZonedDateTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_ZonedDateTime;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_ZonedDateTime::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WasmStreaming(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_WasmStreaming;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_WasmStreaming::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_CodeCacheForTesting(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_CodeCacheForTesting;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_CodeCacheForTesting::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_BackingStore(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut __Cr_shared_ptr_BackingStore_908c5;
    if !shared_ptr_ptr.is_null() {
        __Cr_shared_ptr_BackingStore_908c5::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DisplayNamesInternal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_DisplayNamesInternal;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_DisplayNamesInternal::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_FutexManagedObjectWaitList(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_FutexManagedObjectWaitList;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_FutexManagedObjectWaitList::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_IcuBreakIteratorWithText(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_IcuBreakIteratorWithText;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_IcuBreakIteratorWithText::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PluralRulesInternal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_PluralRulesInternal;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_PluralRulesInternal::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WasmDispatchTableData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_WasmDispatchTableData;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_WasmDispatchTableData::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_NativeModule(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr_NativeModule;
    if !shared_ptr_ptr.is_null() {
        shared_ptr_NativeModule::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl Managed_BreakIterator {
    // static
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_BreakIterator,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_BreakIterator {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_BreakIterator>()) as *mut shared_ptr_BreakIterator,
                    shared_ptr_BreakIterator::__Cr_new_shared_ptr_BreakIterator_ref_2bacf(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_BreakIterator),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_BreakIterator::new_Managed_BreakIterator(Cast_de94(
            Factory::NewForeign_88(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_BreakIterator(GlobalHandles::Create_Managed_BreakIterator(
            Isolate::global_handles(isolate),
            handle.op_deref(),
        ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_Collator {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_Collator,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_Collator {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_Collator>()) as *mut shared_ptr_Collator,
                    shared_ptr_Collator::__Cr_new_shared_ptr_Collator_ref_e4325(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_Collator),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_Collator::new_Managed_Collator(Cast_Managed_Collator_Foreign_Handle(
            Factory::NewForeign_95(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_Collator(GlobalHandles::Create_Managed_Collator(
            Isolate::global_handles(isolate),
            handle.op_deref(),
        ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_DateIntervalFormat {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_DateIntervalFormat,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_DateIntervalFormat {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_DateIntervalFormat>()) as *mut shared_ptr_DateIntervalFormat,
                    shared_ptr_DateIntervalFormat::new_shared_ptr_DateIntervalFormat_ref(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_DateIntervalFormat),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_DateIntervalFormat::new_Managed_DateIntervalFormat(Cast_c72d(
            Factory::NewForeign_92(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_DateIntervalFormat(
            GlobalHandles::Create_Managed_DateIntervalFormat(Isolate::global_handles(isolate), handle.op_deref()),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_ListFormatter {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_ListFormatter,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_ListFormatter {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_ListFormatter>()) as *mut shared_ptr_ListFormatter,
                    shared_ptr_ListFormatter::__Cr_new_shared_ptr_ListFormatter_ref_6a8fd(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_ListFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_ListFormatter::new_Managed_ListFormatter(Cast_09bd(
            Factory::NewForeign_89(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_ListFormatter(GlobalHandles::Create_Managed_ListFormatter(
            Isolate::global_handles(isolate),
            handle.op_deref(),
        ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_Locale {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_Locale,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_Locale {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_Locale>()) as *mut shared_ptr_Locale,
                    shared_ptr_Locale::__Cr_new_shared_ptr_Locale_ref_ed734(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_Locale),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_Locale::new_Managed_Locale(Cast_Managed_Locale_Foreign_Handle(
            Factory::NewForeign_90(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_Locale(GlobalHandles::Create_Managed_Locale(
            Isolate::global_handles(isolate),
            handle.op_deref(),
        ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_RelativeDateTimeFormatter {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_RelativeDateTimeFormatter,
        allocation_type: AllocationType,
    ) -> DirectHandle_42c9 {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_RelativeDateTimeFormatter>())
                        as *mut shared_ptr_RelativeDateTimeFormatter,
                    shared_ptr_RelativeDateTimeFormatter::__Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_69cc1(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_RelativeDateTimeFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_42c9::new_2717(Cast_3d2d(
            Factory::NewForeign_93(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle =
            Handle_Object::new_ee82(GlobalHandles::Create_3112(Isolate::global_handles(isolate), handle.op_deref()));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_SimpleDateFormat {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_SimpleDateFormat,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_SimpleDateFormat {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_SimpleDateFormat>()) as *mut shared_ptr_SimpleDateFormat,
                    shared_ptr_SimpleDateFormat::__Cr_new_shared_ptr_SimpleDateFormat_ref_cf16a(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_SimpleDateFormat),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_SimpleDateFormat::new_Managed_SimpleDateFormat(Cast_6bf7(
            Factory::NewForeign_91(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_SimpleDateFormat(
            GlobalHandles::Create_Managed_SimpleDateFormat(Isolate::global_handles(isolate), handle.op_deref()),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_LocalizedNumberFormatter {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_LocalizedNumberFormatter,
        allocation_type: AllocationType,
    ) -> DirectHandle_Managed_LocalizedNumberFormatter {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_LocalizedNumberFormatter>())
                        as *mut shared_ptr_LocalizedNumberFormatter,
                    shared_ptr_LocalizedNumberFormatter::__Cr_new_shared_ptr_LocalizedNumberFormatter_ref_ad9c5(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_LocalizedNumberFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_Managed_LocalizedNumberFormatter::new_Managed_LocalizedNumberFormatter(Cast_273b(
            Factory::NewForeign_94(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = Handle_Object::new_Managed_LocalizedNumberFormatter(
            GlobalHandles::Create_Managed_LocalizedNumberFormatter(Isolate::global_handles(isolate), handle.op_deref()),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl Managed_FutexManagedObjectWaitList {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_FutexManagedObjectWaitList,
        allocation_type: AllocationType,
    ) -> DirectHandle_36c7 {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = SharedFlag::base_new_bool_ref_758fd(IsSharedAllocationType(allocation_type));
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_FutexManagedObjectWaitList>())
                        as *mut shared_ptr_FutexManagedObjectWaitList,
                    shared_ptr_FutexManagedObjectWaitList::__Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_f8546(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_FutexManagedObjectWaitList),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *SharedFlag::to_bool_ref(&raw const shared) { Isolate::shared_space_isolate(isolate) } else { isolate }
                as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_36c7::new_2733(Cast_93b2(
            Factory::NewForeign_87(Isolate::factory(isolate), destructor as usize, allocation_type),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle =
            Handle_Object::new_04d3(GlobalHandles::Create_88fa(Isolate::global_handles(isolate), handle.op_deref()));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.op_deref().base,
            allocation_type,
        ));
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged_BackingStore {
    // static
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: __Cr_shared_ptr_BackingStore_908c5,
    ) -> DirectHandle_TrustedManaged_BackingStore {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<__Cr_shared_ptr_BackingStore_908c5>())
                        as *mut __Cr_shared_ptr_BackingStore_908c5,
                    __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_BackingStore),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_TrustedManaged_BackingStore::new_TrustedManaged_BackingStore(TrustedCast_5b5f(
            Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            Cast_Object_377b(handle.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged_WasmDispatchTableData {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_WasmDispatchTableData,
    ) -> DirectHandle_0426 {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_WasmDispatchTableData>())
                        as *mut shared_ptr_WasmDispatchTableData,
                    shared_ptr_WasmDispatchTableData::new_shared_ptr_WasmDispatchTableData_ref(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_WasmDispatchTableData),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_0426::new_1dff(TrustedCast_f93c(
            Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            Cast_Object_7af2(handle.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl TrustedManaged_NativeModule {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr_NativeModule,
    ) -> DirectHandle_TrustedManaged_NativeModule {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor: *mut ManagedPtrDestructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr_NativeModule>()) as *mut shared_ptr_NativeModule,
                    shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_NativeModule),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle_TrustedManaged_NativeModule::new_TrustedManaged_NativeModule(TrustedCast_d49e(
            Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
            SourceLocation::CurrentIfDebug(),
        ));
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            Cast_Object_e709(handle.op_deref(), SourceLocation::CurrentIfDebug()),
        );
        (*destructor).global_handle_location_ = global_handle.base.location();
        GlobalHandles::MakeWeak_usize_ptr(
            (*destructor).global_handle_location_,
            destructor as *mut rt::c_void,
            Some(ManagedObjectFinalizer),
            weak_callback_type::kParameter,
        );
        Isolate::RegisterManagedPtrDestructor(isolate, destructor);
        handle
    }
}

impl CppGCManagedBase {
    #[inline]
    pub unsafe fn GetWrapper(this: *const Self) -> *mut CppGCManagedWrapper {
        HeapObject::ReadCppHeapPointerField(
            this as *const HeapObject,
            offset_of!(Self, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(Isolate::Current()),
            CppHeapPointerTagRange::new(kCppGCManagedTag),
        ) as *mut CppGCManagedWrapper
    }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> usize {
        CppGCManagedWrapper::estimated_size(Self::GetWrapper(this))
    }
}

impl CppGCManaged_Duration {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_Duration,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_Duration {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_Duration = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_Duration>()) as *mut shared_ptr_Duration,
            shared_ptr_Duration::__Cr_new_shared_ptr_Duration_ref_b6c8b(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_fc67(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_Duration_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_Duration),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_Duration(Cast_43e9(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_Instant {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_Instant,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_Instant {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_Instant = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_Instant>()) as *mut shared_ptr_Instant,
            shared_ptr_Instant::__Cr_new_shared_ptr_Instant_ref_ca078(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_3b2b(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_Instant_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_Instant),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_Instant(Cast_db8b(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PlainDate {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PlainDate,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PlainDate {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PlainDate = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PlainDate>()) as *mut shared_ptr_PlainDate,
            shared_ptr_PlainDate::__Cr_new_shared_ptr_PlainDate_ref_0fb4a(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_580e(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PlainDate_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PlainDate),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PlainDate(Cast_1c1e(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PlainDateTime {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PlainDateTime,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PlainDateTime {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PlainDateTime = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PlainDateTime>()) as *mut shared_ptr_PlainDateTime,
            shared_ptr_PlainDateTime::__Cr_new_shared_ptr_PlainDateTime_ref_64392(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_07ec(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PlainDateTime_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PlainDateTime),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PlainDateTime(Cast_29e5(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PlainMonthDay {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PlainMonthDay,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PlainMonthDay {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PlainMonthDay = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PlainMonthDay>()) as *mut shared_ptr_PlainMonthDay,
            shared_ptr_PlainMonthDay::__Cr_new_shared_ptr_PlainMonthDay_ref_6af85(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_4abc(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PlainMonthDay_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PlainMonthDay),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PlainMonthDay(Cast_34cb(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PlainTime {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PlainTime,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PlainTime {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PlainTime = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PlainTime>()) as *mut shared_ptr_PlainTime,
            shared_ptr_PlainTime::__Cr_new_shared_ptr_PlainTime_ref_849c8(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_1e8b(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PlainTime_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PlainTime),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PlainTime(Cast_d6bf(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PlainYearMonth {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PlainYearMonth,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PlainYearMonth {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PlainYearMonth = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PlainYearMonth>()) as *mut shared_ptr_PlainYearMonth,
            shared_ptr_PlainYearMonth::__Cr_new_shared_ptr_PlainYearMonth_ref_abe3f(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_e1a6(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PlainYearMonth_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PlainYearMonth),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PlainYearMonth(Cast_909c(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_ZonedDateTime {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_ZonedDateTime,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_ZonedDateTime {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_ZonedDateTime = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_ZonedDateTime>()) as *mut shared_ptr_ZonedDateTime,
            shared_ptr_ZonedDateTime::__Cr_new_shared_ptr_ZonedDateTime_ref_36812(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_4883(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_ZonedDateTime_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_ZonedDateTime),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_ZonedDateTime(Cast_6237(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_WasmStreaming {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_WasmStreaming,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_WasmStreaming {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_WasmStreaming = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_WasmStreaming>()) as *mut shared_ptr_WasmStreaming,
            shared_ptr_WasmStreaming::__Cr_new_shared_ptr_WasmStreaming_ref_981ef(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_1915(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_WasmStreaming_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_WasmStreaming),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_WasmStreaming(Cast_36e3(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_CodeCacheForTesting {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_CodeCacheForTesting,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_CodeCacheForTesting {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_CodeCacheForTesting = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_CodeCacheForTesting>()) as *mut shared_ptr_CodeCacheForTesting,
            shared_ptr_CodeCacheForTesting::__Cr_new_shared_ptr_CodeCacheForTesting_ref_56142(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_f5b4(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_CodeCacheForTesting_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_CodeCacheForTesting),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_CodeCacheForTesting(Cast_c3bd(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_BackingStore {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: __Cr_shared_ptr_BackingStore_908c5,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_BackingStore {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut __Cr_shared_ptr_BackingStore_908c5 = rt::new_at(
            rt::operator_new(size_of::<__Cr_shared_ptr_BackingStore_908c5>())
                as *mut __Cr_shared_ptr_BackingStore_908c5,
            __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_564e(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_BackingStore_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_BackingStore),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_BackingStore(Cast_9bc9(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_DisplayNamesInternal {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_DisplayNamesInternal,
        allocation_type: AllocationType,
    ) -> Handle_25ad {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_DisplayNamesInternal = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_DisplayNamesInternal>()) as *mut shared_ptr_DisplayNamesInternal,
            shared_ptr_DisplayNamesInternal::__Cr_new_shared_ptr_DisplayNamesInternal_ref_e41b3(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_d8dd(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_DisplayNamesInternal_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_DisplayNamesInternal),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_d90a(Cast_97be(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_IcuBreakIteratorWithText {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_IcuBreakIteratorWithText,
        allocation_type: AllocationType,
    ) -> Handle_4be2 {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_IcuBreakIteratorWithText = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_IcuBreakIteratorWithText>())
                as *mut shared_ptr_IcuBreakIteratorWithText,
            shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_3dc82(
                &raw mut shared_ptr,
            ),
        );
        let destructor = MakeGarbageCollected_8617(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_IcuBreakIteratorWithText_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_IcuBreakIteratorWithText),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_fa76(Cast_1490(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_PluralRulesInternal {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_PluralRulesInternal,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_PluralRulesInternal {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_PluralRulesInternal = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_PluralRulesInternal>()) as *mut shared_ptr_PluralRulesInternal,
            shared_ptr_PluralRulesInternal::__Cr_new_shared_ptr_PluralRulesInternal_ref_110b0(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_b262(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_PluralRulesInternal_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_PluralRulesInternal),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_PluralRulesInternal(Cast_070f(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_NativeModule {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr_NativeModule,
        allocation_type: AllocationType,
    ) -> Handle_CppGCManaged_NativeModule {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr: *mut shared_ptr_NativeModule = rt::new_at(
            rt::operator_new(size_of::<shared_ptr_NativeModule>()) as *mut shared_ptr_NativeModule,
            shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_7b16(
            CppHeap::GetAllocationHandle(crate::include::v8_isolate::Isolate::GetCppHeap(
                isolate as *const crate::include::v8_isolate::Isolate,
            )),
            TypeIdForManaged_NativeModule_value_.p(),
            &raw mut estimated_size,
            &raw mut shared_ptr_ptr,
            Some(Destructor_NativeModule),
            &mut (isolate as *mut crate::include::v8_isolate::Isolate),
            &mut rt::scoped(Isolate::cpp_heap_isolate_alive_token(isolate)).0,
        );
        let raw: Tagged_CppGCManagedBase =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).op_deref();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            Tagged_ea67::new_CppGCManagedBase(raw),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        handle_CppGCManaged_NativeModule(Cast_38eb(raw, SourceLocation::CurrentIfDebug()), isolate)
    }
}

impl CppGCManaged_Duration {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_Duration_Ptr {
        CppGCManaged_Duration_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_Instant {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_Instant_Ptr { CppGCManaged_Instant_Ptr::new(Self::get(this)) }
}

impl CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PlainDate_Ptr {
        CppGCManaged_PlainDate_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PlainDateTime_Ptr {
        CppGCManaged_PlainDateTime_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PlainMonthDay_Ptr {
        CppGCManaged_PlainMonthDay_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PlainTime_Ptr {
        CppGCManaged_PlainTime_Ptr::new_shared_ptr_PlainTime(Self::get(this))
    }
}

impl CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PlainYearMonth_Ptr {
        CppGCManaged_PlainYearMonth_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_ZonedDateTime_Ptr {
        CppGCManaged_ZonedDateTime_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_CodeCacheForTesting {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_CodeCacheForTesting_Ptr {
        CppGCManaged_CodeCacheForTesting_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_BackingStore_Ptr {
        CppGCManaged_BackingStore_Ptr::new_shared_ptr_BackingStore(Self::get(this))
    }
}

impl CppGCManaged_DisplayNamesInternal {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_DisplayNamesInternal_Ptr {
        CppGCManaged_DisplayNamesInternal_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_IcuBreakIteratorWithText_Ptr {
        CppGCManaged_IcuBreakIteratorWithText_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_PluralRulesInternal_Ptr {
        CppGCManaged_PluralRulesInternal_Ptr::new(Self::get(this))
    }
}

impl CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> CppGCManaged_NativeModule_Ptr {
        CppGCManaged_NativeModule_Ptr::new_shared_ptr_NativeModule(Self::get(this))
    }
}

impl CppGCManaged_Instant {
    #[inline]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut Instant {
        (*Self::GetSharedPtr(this)).get()
    }
}

impl CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut NativeModule {
        (*Self::GetSharedPtr(this)).get()
    }
}

impl CppGCManaged_Duration {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_Duration {
        shared_ptr_Duration::__Cr_new_shared_ptr_Duration_ref_135ca(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_Instant {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_Instant {
        shared_ptr_Instant::__Cr_new_shared_ptr_Instant_ref_18603(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PlainDate {
        shared_ptr_PlainDate::__Cr_new_shared_ptr_PlainDate_ref_9d90f(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PlainDateTime {
        shared_ptr_PlainDateTime::__Cr_new_shared_ptr_PlainDateTime_ref_0a10b(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PlainMonthDay {
        shared_ptr_PlainMonthDay::__Cr_new_shared_ptr_PlainMonthDay_ref_7d027(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PlainTime {
        shared_ptr_PlainTime::__Cr_new_shared_ptr_PlainTime_ref_88bfb(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PlainYearMonth {
        shared_ptr_PlainYearMonth::__Cr_new_shared_ptr_PlainYearMonth_ref_9e3a9(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_ZonedDateTime {
        shared_ptr_ZonedDateTime::__Cr_new_shared_ptr_ZonedDateTime_ref_c8224(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_WasmStreaming {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_WasmStreaming {
        shared_ptr_WasmStreaming::__Cr_new_shared_ptr_WasmStreaming_ref_8c1c7(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_CodeCacheForTesting {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_CodeCacheForTesting {
        shared_ptr_CodeCacheForTesting::__Cr_new_shared_ptr_CodeCacheForTesting_ref_b8bf9(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn get(this: *const Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_DisplayNamesInternal {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_DisplayNamesInternal {
        shared_ptr_DisplayNamesInternal::__Cr_new_shared_ptr_DisplayNamesInternal_ref_42f17(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_IcuBreakIteratorWithText {
        shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_94282(
            *Self::GetSharedPtr(this),
        )
    }
}

impl CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_PluralRulesInternal {
        shared_ptr_PluralRulesInternal::__Cr_new_shared_ptr_PluralRulesInternal_ref_d7df2(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn get(this: *const Self) -> shared_ptr_NativeModule {
        shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_dcb54(*Self::GetSharedPtr(this))
    }
}

impl CppGCManaged_Duration {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_Duration {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_Duration::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_Duration
    }
}

impl CppGCManaged_Instant {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_Instant {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_Instant::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_Instant
    }
}

impl CppGCManaged_PlainDate {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PlainDate {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PlainDate::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PlainDate
    }
}

impl CppGCManaged_PlainDateTime {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PlainDateTime {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PlainDateTime::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PlainDateTime
    }
}

impl CppGCManaged_PlainMonthDay {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PlainMonthDay {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PlainMonthDay::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PlainMonthDay
    }
}

impl CppGCManaged_PlainTime {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PlainTime {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PlainTime::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PlainTime
    }
}

impl CppGCManaged_PlainYearMonth {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PlainYearMonth {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PlainYearMonth::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PlainYearMonth
    }
}

impl CppGCManaged_ZonedDateTime {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_ZonedDateTime {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_ZonedDateTime::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_ZonedDateTime
    }
}

impl CppGCManaged_WasmStreaming {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_WasmStreaming {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_WasmStreaming::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_WasmStreaming
    }
}

impl CppGCManaged_CodeCacheForTesting {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_CodeCacheForTesting {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_CodeCacheForTesting::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_CodeCacheForTesting
    }
}

impl CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_BackingStore::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut __Cr_shared_ptr_BackingStore_908c5
    }
}

impl CppGCManaged_DisplayNamesInternal {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_DisplayNamesInternal {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_DisplayNamesInternal::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_DisplayNamesInternal
    }
}

impl CppGCManaged_IcuBreakIteratorWithText {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_IcuBreakIteratorWithText {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_IcuBreakIteratorWithText::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_IcuBreakIteratorWithText
    }
}

impl CppGCManaged_PluralRulesInternal {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_PluralRulesInternal {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_PluralRulesInternal::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_PluralRulesInternal
    }
}

impl CppGCManaged_NativeModule {
    #[inline]
    pub unsafe fn GetSharedPtr(this: *const Self) -> *mut shared_ptr_NativeModule {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = CmpEQImpl_ManagedTypeId_ManagedTypeId(
            CppGCManagedWrapper::type_id(wrapper),
            TypeIdForManaged_NativeModule::value,
        );
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr_NativeModule
    }
}

impl CppGCManaged_WasmStreaming {
    pub unsafe fn SetManagedObject(
        this: *mut Self,
        mut new_managed: shared_ptr_WasmStreaming,
        isolate: *mut Isolate,
        new_estimated_size: usize,
    ) {
        let _new_managed = rt::guard(&raw mut new_managed);
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        shared_ptr_WasmStreaming::op_assign(Self::GetSharedPtr(this), &raw mut new_managed);
        CppGCManagedWrapper::UpdateEstimatedSize(wrapper, new_estimated_size, isolate);
    }
}

impl CppGCManaged_BackingStore {
    pub unsafe fn SetManagedObject(
        this: *mut Self,
        mut new_managed: __Cr_shared_ptr_BackingStore_908c5,
        isolate: *mut Isolate,
        new_estimated_size: usize,
    ) {
        let _new_managed = rt::guard(&raw mut new_managed);
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        __Cr_shared_ptr_BackingStore_908c5::op_assign(Self::GetSharedPtr(this), &raw mut new_managed);
        CppGCManagedWrapper::UpdateEstimatedSize(wrapper, new_estimated_size, isolate);
    }
}

// Called by the GC in its second pass when a Managed<CppType> is
// garbage collected.
pub unsafe fn ManagedObjectFinalizerSecondPass(data: *const WeakCallbackInfo_void) {
    let destructor = WeakCallbackInfo_void::GetParameter(data) as *mut ManagedPtrDestructor;
    let isolate = WeakCallbackInfo_void::GetIsolate(data) as *mut Isolate;
    Isolate::UnregisterManagedPtrDestructor(isolate, destructor);
    rt::known((*destructor).destructor_)((*destructor).shared_ptr_ptr_);
    let accounter_isolate: *mut Isolate = if *SharedFlag::to_bool_ref(&raw const (*destructor).shared_) {
        Isolate::shared_space_isolate(isolate)
    } else {
        isolate
    };
    ExternalMemoryAccounter::Decrease(
        destructor as *mut ExternalMemoryAccounter,
        accounter_isolate as *mut crate::include::v8_isolate::Isolate,
        (*destructor).estimated_size_,
    );
    ExternalPointerTable_ManagedResource::ZapExternalPointerTableEntry(
        destructor as *mut ExternalPointerTable_ManagedResource,
    );
    if !destructor.is_null() {
        ManagedPtrDestructor::dtor(destructor);
        Malloced::op_delete(destructor as *mut rt::c_void);
    }
}

impl ManagedPtrDestructor {
    pub unsafe fn UpdateEstimatedSize(this: *mut Self, new_estimated_size: usize, isolate: *mut Isolate) {
        if (*this).estimated_size_ == new_estimated_size {
            return;
        }
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        if (*this).estimated_size_ < new_estimated_size {
            ExternalMemoryAccounter::Increase(
                this as *mut ExternalMemoryAccounter,
                v8_isolate,
                new_estimated_size.wrapping_sub((*this).estimated_size_),
            );
        } else {
            ExternalMemoryAccounter::Decrease(
                this as *mut ExternalMemoryAccounter,
                v8_isolate,
                (*this).estimated_size_.wrapping_sub(new_estimated_size),
            );
        }
        (*this).estimated_size_ = new_estimated_size;
    }
}

pub unsafe fn ManagedObjectFinalizer(data: *const WeakCallbackInfo_void) {
    let destructor = WeakCallbackInfo_void::GetParameter(data) as *mut ManagedPtrDestructor;
    GlobalHandles::Destroy((*destructor).global_handle_location_);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    WeakCallbackInfo_void::SetSecondPassCallback(data, Some(ManagedObjectFinalizerSecondPass));
}

impl CppGCManagedWrapper {
    pub unsafe fn UpdateEstimatedSize(this: *mut Self, new_estimated_size: usize, isolate: *mut Isolate) {
        if (*this).estimated_size_ == new_estimated_size {
            return;
        }
        let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
        if (*this).estimated_size_ < new_estimated_size {
            ExternalMemoryAccounter::Increase(
                this as *mut ExternalMemoryAccounter,
                v8_isolate,
                new_estimated_size.wrapping_sub((*this).estimated_size_),
            );
        } else {
            ExternalMemoryAccounter::Decrease(
                this as *mut ExternalMemoryAccounter,
                v8_isolate,
                (*this).estimated_size_.wrapping_sub(new_estimated_size),
            );
        }
        (*this).estimated_size_ = new_estimated_size;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedWrapper {
    pub type_id_: ManagedTypeId,
    pub estimated_size_: usize,
    pub shared_ptr_ptr_: *mut rt::c_void,
    pub destructor_: Option<unsafe fn(*mut rt::c_void)>,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub isolate_alive_token_: shared_ptr_bool,
}

impl CppGCManagedWrapper {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        type_id: ManagedTypeId,
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        isolate: *mut crate::include::v8_isolate::Isolate,
        mut isolate_alive_token: shared_ptr_bool,
    ) {
        let _isolate_alive_token = rt::guard(&raw mut isolate_alive_token);
        (*this).type_id_ = type_id;
        (*this).estimated_size_ = estimated_size;
        (*this).shared_ptr_ptr_ = shared_ptr_ptr;
        (*this).destructor_ = destructor;
        (*this).isolate_ = isolate;
        (*this).isolate_alive_token_ =
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(&raw mut isolate_alive_token);
        if (*this).estimated_size_ > 0 && !(*this).isolate_.is_null() {
            ExternalMemoryAccounter::Increase(
                this as *mut ExternalMemoryAccounter,
                (*this).isolate_,
                (*this).estimated_size_,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).estimated_size_ > 0 && *(*this).isolate_alive_token_.op_deref() {
            ExternalMemoryAccounter::Decrease(
                this as *mut ExternalMemoryAccounter,
                (*this).isolate_,
                (*this).estimated_size_,
            );
        }
        if (*this).destructor_.is_some() {
            rt::known((*this).destructor_)((*this).shared_ptr_ptr_);
        }
        ExternalMemoryAccounter::dtor(this as *mut ExternalMemoryAccounter);
        shared_ptr_bool::dtor(&raw mut (*this).isolate_alive_token_);
    }

    #[inline]
    pub unsafe fn type_id(this: *const Self) -> ManagedTypeId { (*this).type_id_ }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> usize { (*this).estimated_size_ }

    #[inline]
    pub unsafe fn shared_ptr_ptr(this: *const Self) -> *mut rt::c_void { (*this).shared_ptr_ptr_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedBase {
    pub base: HeapObject,
    pub cpp_gc_wrapper_: CppHeapPointerMember,
}

impl CppGCManagedBase {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Duration {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Instant {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainDate {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainDateTime {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainMonthDay {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainTime {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainYearMonth {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_ZonedDateTime {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_WasmStreaming {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_CodeCacheForTesting {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_BackingStore {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_DisplayNamesInternal {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_IcuBreakIteratorWithText {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PluralRulesInternal {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_NativeModule {
    pub base: CppGCManagedBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Duration_Ptr {
    pub ptr_: shared_ptr_Duration,
}

impl rt::Destroy for CppGCManaged_Duration_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_Duration_Ptr) { CppGCManaged_Duration_Ptr::dtor(this) }
}

impl CppGCManaged_Duration_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Duration::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Instant_Ptr {
    pub ptr_: shared_ptr_Instant,
}

impl rt::Destroy for CppGCManaged_Instant_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_Instant_Ptr) { CppGCManaged_Instant_Ptr::dtor(this) }
}

impl CppGCManaged_Instant_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Instant::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainDate_Ptr {
    pub ptr_: shared_ptr_PlainDate,
}

impl rt::Destroy for CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PlainDate_Ptr) { CppGCManaged_PlainDate_Ptr::dtor(this) }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PlainDate::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainDateTime_Ptr {
    pub ptr_: shared_ptr_PlainDateTime,
}

impl rt::Destroy for CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PlainDateTime_Ptr) { CppGCManaged_PlainDateTime_Ptr::dtor(this) }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PlainDateTime::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainMonthDay_Ptr {
    pub ptr_: shared_ptr_PlainMonthDay,
}

impl rt::Destroy for CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PlainMonthDay_Ptr) { CppGCManaged_PlainMonthDay_Ptr::dtor(this) }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PlainMonthDay::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainTime_Ptr {
    pub ptr_: shared_ptr_PlainTime,
}

impl rt::Destroy for CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PlainTime_Ptr) { CppGCManaged_PlainTime_Ptr::dtor(this) }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PlainTime::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PlainYearMonth_Ptr {
    pub ptr_: shared_ptr_PlainYearMonth,
}

impl rt::Destroy for CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PlainYearMonth_Ptr) { CppGCManaged_PlainYearMonth_Ptr::dtor(this) }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PlainYearMonth::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_ZonedDateTime_Ptr {
    pub ptr_: shared_ptr_ZonedDateTime,
}

impl rt::Destroy for CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_ZonedDateTime_Ptr) { CppGCManaged_ZonedDateTime_Ptr::dtor(this) }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_ZonedDateTime::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_CodeCacheForTesting_Ptr {
    pub ptr_: shared_ptr_CodeCacheForTesting,
}

impl rt::Destroy for CppGCManaged_CodeCacheForTesting_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_CodeCacheForTesting_Ptr) {
        CppGCManaged_CodeCacheForTesting_Ptr::dtor(this)
    }
}

impl CppGCManaged_CodeCacheForTesting_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_CodeCacheForTesting::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_BackingStore_Ptr {
    pub ptr_: __Cr_shared_ptr_BackingStore_908c5,
}

impl rt::Destroy for CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_BackingStore_Ptr) { CppGCManaged_BackingStore_Ptr::dtor(this) }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_BackingStore_908c5::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_DisplayNamesInternal_Ptr {
    pub ptr_: shared_ptr_DisplayNamesInternal,
}

impl rt::Destroy for CppGCManaged_DisplayNamesInternal_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_DisplayNamesInternal_Ptr) {
        CppGCManaged_DisplayNamesInternal_Ptr::dtor(this)
    }
}

impl CppGCManaged_DisplayNamesInternal_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_DisplayNamesInternal::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_IcuBreakIteratorWithText_Ptr {
    pub ptr_: shared_ptr_IcuBreakIteratorWithText,
}

impl rt::Destroy for CppGCManaged_IcuBreakIteratorWithText_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_IcuBreakIteratorWithText_Ptr) {
        CppGCManaged_IcuBreakIteratorWithText_Ptr::dtor(this)
    }
}

impl CppGCManaged_IcuBreakIteratorWithText_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_IcuBreakIteratorWithText::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_PluralRulesInternal_Ptr {
    pub ptr_: shared_ptr_PluralRulesInternal,
}

impl rt::Destroy for CppGCManaged_PluralRulesInternal_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_PluralRulesInternal_Ptr) {
        CppGCManaged_PluralRulesInternal_Ptr::dtor(this)
    }
}

impl CppGCManaged_PluralRulesInternal_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_PluralRulesInternal::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_NativeModule_Ptr {
    pub ptr_: shared_ptr_NativeModule,
}

impl rt::Destroy for CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_NativeModule_Ptr) { CppGCManaged_NativeModule_Ptr::dtor(this) }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_NativeModule::dtor(&raw mut (*this).ptr_); }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: shared_ptr_PlainTime::new() } }

    #[inline(always)]
    pub unsafe fn new_Ptr_ref(other: *mut Self) -> Self {
        Self { ptr_: shared_ptr_PlainTime::__Cr_new_shared_ptr_PlainTime_ref_849c8(&raw mut (*other).ptr_) }
    }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn new(other: *mut Self) -> Self {
        Self {
            ptr_: __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(
                &raw mut (*other).ptr_,
            ),
        }
    }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        shared_ptr_PlainTime::op_assign(&raw mut (*this).ptr_, &raw mut (*other).ptr_);
        this
    }
}

impl CppGCManaged_Duration_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Duration { (*this).ptr_.get() }
}

impl CppGCManaged_Instant_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Instant { (*this).ptr_.get() }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PlainDate { (*this).ptr_.get() }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PlainDateTime { (*this).ptr_.get() }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PlainMonthDay { (*this).ptr_.get() }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PlainTime { (*this).ptr_.get() }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PlainYearMonth { (*this).ptr_.get() }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ZonedDateTime { (*this).ptr_.get() }
}

impl CppGCManaged_CodeCacheForTesting_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CodeCacheForTesting { (*this).ptr_.get() }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut BackingStore { (*this).ptr_.get() }
}

impl CppGCManaged_DisplayNamesInternal_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut DisplayNamesInternal { (*this).ptr_.get() }
}

impl CppGCManaged_IcuBreakIteratorWithText_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut IcuBreakIteratorWithText { (*this).ptr_.get() }
}

impl CppGCManaged_PluralRulesInternal_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut PluralRulesInternal { (*this).ptr_.get() }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut NativeModule { (*this).ptr_.get() }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const PlainDate { self.ptr_.get() }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const PlainDateTime { self.ptr_.get() }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const PlainMonthDay { self.ptr_.get() }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const PlainYearMonth { self.ptr_.get() }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const ZonedDateTime { self.ptr_.get() }
}

impl CppGCManaged_Duration_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Duration { (*this).ptr_.op_deref() }
}

impl CppGCManaged_Instant_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Instant { (*this).ptr_.op_deref() }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PlainDate { (*this).ptr_.op_deref() }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PlainDateTime { (*this).ptr_.op_deref() }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PlainMonthDay { (*this).ptr_.op_deref() }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PlainTime { (*this).ptr_.op_deref() }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PlainYearMonth { (*this).ptr_.op_deref() }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ZonedDateTime { (*this).ptr_.op_deref() }
}

impl CppGCManaged_Duration_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut Duration { (*this).ptr_.get() }
}

impl CppGCManaged_Instant_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut Instant { (*this).ptr_.get() }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut PlainDate { (*this).ptr_.get() }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut PlainDateTime { (*this).ptr_.get() }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut PlainMonthDay { (*this).ptr_.get() }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut PlainTime { (*this).ptr_.get() }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut PlainYearMonth { (*this).ptr_.get() }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut ZonedDateTime { (*this).ptr_.get() }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut BackingStore { (*this).ptr_.get() }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut NativeModule { (*this).ptr_.get() }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_4ef24(this: *mut Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_97196((*this).ptr_)
    }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_PlainDate {
        shared_ptr_PlainDate::__Cr_new_shared_ptr_PlainDate_ref_0fb4a(&raw mut (*this).ptr_)
    }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_ZonedDateTime {
        shared_ptr_ZonedDateTime::__Cr_new_shared_ptr_ZonedDateTime_ref_36812(&raw mut (*this).ptr_)
    }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_84054(this: *mut Self) -> __Cr_shared_ptr_BackingStore_908c5 {
        __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut (*this).ptr_)
    }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_c593a(this: *mut Self) -> shared_ptr_NativeModule {
        shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut (*this).ptr_)
    }
}

impl CppGCManaged_Duration_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_Duration) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_Duration::__Cr_new_shared_ptr_Duration_ref_b6c8b(&raw mut ptr) }
    }
}

impl CppGCManaged_Instant_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_Instant) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_Instant::__Cr_new_shared_ptr_Instant_ref_ca078(&raw mut ptr) }
    }
}

impl CppGCManaged_PlainDate_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_PlainDate) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PlainDate::__Cr_new_shared_ptr_PlainDate_ref_0fb4a(&raw mut ptr) }
    }
}

impl CppGCManaged_PlainDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_PlainDateTime) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PlainDateTime::__Cr_new_shared_ptr_PlainDateTime_ref_64392(&raw mut ptr) }
    }
}

impl CppGCManaged_PlainMonthDay_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_PlainMonthDay) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PlainMonthDay::__Cr_new_shared_ptr_PlainMonthDay_ref_6af85(&raw mut ptr) }
    }
}

impl CppGCManaged_PlainTime_Ptr {
    #[inline(always)]
    pub unsafe fn new_shared_ptr_PlainTime(mut ptr: shared_ptr_PlainTime) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PlainTime::__Cr_new_shared_ptr_PlainTime_ref_849c8(&raw mut ptr) }
    }
}

impl CppGCManaged_PlainYearMonth_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_PlainYearMonth) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PlainYearMonth::__Cr_new_shared_ptr_PlainYearMonth_ref_abe3f(&raw mut ptr) }
    }
}

impl CppGCManaged_ZonedDateTime_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_ZonedDateTime) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_ZonedDateTime::__Cr_new_shared_ptr_ZonedDateTime_ref_36812(&raw mut ptr) }
    }
}

impl CppGCManaged_CodeCacheForTesting_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_CodeCacheForTesting) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_CodeCacheForTesting::__Cr_new_shared_ptr_CodeCacheForTesting_ref_56142(&raw mut ptr) }
    }
}

impl CppGCManaged_BackingStore_Ptr {
    #[inline(always)]
    pub unsafe fn new_shared_ptr_BackingStore(mut ptr: __Cr_shared_ptr_BackingStore_908c5) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: __Cr_shared_ptr_BackingStore_908c5::__Cr_new_shared_ptr_BackingStore_ref_0b2c6(&raw mut ptr) }
    }
}

impl CppGCManaged_DisplayNamesInternal_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_DisplayNamesInternal) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_DisplayNamesInternal::__Cr_new_shared_ptr_DisplayNamesInternal_ref_e41b3(&raw mut ptr) }
    }
}

impl CppGCManaged_IcuBreakIteratorWithText_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_IcuBreakIteratorWithText) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self {
            ptr_: shared_ptr_IcuBreakIteratorWithText::__Cr_new_shared_ptr_IcuBreakIteratorWithText_ref_3dc82(
                &raw mut ptr,
            ),
        }
    }
}

impl CppGCManaged_PluralRulesInternal_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_PluralRulesInternal) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_PluralRulesInternal::__Cr_new_shared_ptr_PluralRulesInternal_ref_110b0(&raw mut ptr) }
    }
}

impl CppGCManaged_NativeModule_Ptr {
    #[inline(always)]
    pub unsafe fn new_shared_ptr_NativeModule(mut ptr: shared_ptr_NativeModule) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_NativeModule::__Cr_new_shared_ptr_NativeModule_ref_83802(&raw mut ptr) }
    }
}

impl CppGCManaged_BackingStore {
    #[inline]
    pub unsafe fn UpdateEstimatedSize(this: *mut Self, new_estimated_size: usize, isolate: *mut Isolate) {
        CppGCManagedWrapper::UpdateEstimatedSize(
            CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase),
            new_estimated_size,
            isolate,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_WasmStreaming {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_CodeCacheForTesting {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_BackingStore {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_DisplayNamesInternal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_IcuBreakIteratorWithText {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_PluralRulesInternal {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged_NativeModule {
    pub _empty: u8,
}

impl TypeIdForManaged_WasmStreaming {
    pub const value: ManagedTypeId = WasmStreaming::kTypeID;
}

pub static TypeIdForManaged_WasmStreaming_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_WasmStreaming::value);

impl TypeIdForManaged_CodeCacheForTesting {
    pub const value: ManagedTypeId = CodeCacheForTesting::kTypeID;
}

pub static TypeIdForManaged_CodeCacheForTesting_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_CodeCacheForTesting::value);

impl TypeIdForManaged_BackingStore {
    pub const value: ManagedTypeId = BackingStore::kTypeID;
}

pub static TypeIdForManaged_BackingStore_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_BackingStore::value);

impl TypeIdForManaged_DisplayNamesInternal {
    pub const value: ManagedTypeId = DisplayNamesInternal::kTypeID;
}

pub static TypeIdForManaged_DisplayNamesInternal_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_DisplayNamesInternal::value);

impl TypeIdForManaged_IcuBreakIteratorWithText {
    pub const value: ManagedTypeId = IcuBreakIteratorWithText::kTypeID;
}

pub static TypeIdForManaged_IcuBreakIteratorWithText_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_IcuBreakIteratorWithText::value);

impl TypeIdForManaged_PluralRulesInternal {
    pub const value: ManagedTypeId = PluralRulesInternal::kTypeID;
}

pub static TypeIdForManaged_PluralRulesInternal_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_PluralRulesInternal::value);

impl TypeIdForManaged_NativeModule {
    pub const value: ManagedTypeId = NativeModule::kTypeID;
}

pub static TypeIdForManaged_NativeModule_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged_NativeModule::value);

// Implements a doubly-linked lists of destructors for the isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtrDestructor {
    pub base: ExternalPointerTable_ManagedResource,
    // Estimated size of external memory associated with the managed object.
    // This is used to adjust the garbage collector's heuristics upon
    // allocation and deallocation of a managed object.
    pub estimated_size_: usize,
    pub prev_: *mut ManagedPtrDestructor,
    pub next_: *mut ManagedPtrDestructor,
    pub shared_ptr_ptr_: *mut rt::c_void,
    pub destructor_: Option<unsafe fn(*mut rt::c_void)>,
    pub shared_: SharedFlag,
    pub global_handle_location_: *mut usize,
}

impl ManagedPtrDestructor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ExternalMemoryAccounter::dtor(this as *mut ExternalMemoryAccounter); }

    #[inline]
    pub unsafe fn new(
        estimated_size: usize,
        shared_ptr_ptr: *mut rt::c_void,
        destructor: Option<unsafe fn(*mut rt::c_void)>,
        shared: SharedFlag,
    ) -> Self {
        Self {
            base: ExternalPointerTable_ManagedResource::new(),
            estimated_size_: estimated_size,
            prev_: std::ptr::null_mut::<Self>(),
            next_: std::ptr::null_mut::<Self>(),
            shared_ptr_ptr_: shared_ptr_ptr,
            destructor_: destructor,
            shared_: shared,
            global_handle_location_: std::ptr::null_mut::<usize>(),
        }
    }
}

// The use of {Managed<T>} is deprecated. Use {CppGCManaged<T>} instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_BreakIterator {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_Collator {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_DateIntervalFormat {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_ListFormatter {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_Locale {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_RelativeDateTimeFormatter {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_SimpleDateFormat {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_LocalizedNumberFormatter {
    pub base: Foreign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_FutexManagedObjectWaitList {
    pub base: Foreign,
}

// Exposes the underlying C++ object and keeps the ref counter incremented.
//
// Usage examples:
//
//   managed1.ptr()->DoStuff();  // `Ptr` lives till end of full-expression
//
//   ReadFrom(*managed2.ptr());  // ditto
//
//   Managed<T>::Ptr ptr = managed3.ptr();  // kept for multiple statements
//   ReadFrom(*ptr);
//   WriteTo(ptr.raw());
//
// Note: it's generally unsafe to dereference the raw pointer after the `Ptr`
// went out of scope and GC happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_BreakIterator_Ptr {
    pub ptr_: shared_ptr_BreakIterator,
}

impl rt::Destroy for Managed_BreakIterator_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_BreakIterator_Ptr) { Managed_BreakIterator_Ptr::dtor(this) }
}

impl Managed_BreakIterator_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_BreakIterator::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_Collator_Ptr {
    pub ptr_: shared_ptr_Collator,
}

impl rt::Destroy for Managed_Collator_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_Collator_Ptr) { Managed_Collator_Ptr::dtor(this) }
}

impl Managed_Collator_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Collator::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_ListFormatter_Ptr {
    pub ptr_: shared_ptr_ListFormatter,
}

impl rt::Destroy for Managed_ListFormatter_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_ListFormatter_Ptr) { Managed_ListFormatter_Ptr::dtor(this) }
}

impl Managed_ListFormatter_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_ListFormatter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_Locale_Ptr {
    pub ptr_: shared_ptr_Locale,
}

impl rt::Destroy for Managed_Locale_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_Locale_Ptr) { Managed_Locale_Ptr::dtor(this) }
}

impl Managed_Locale_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Locale::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_RelativeDateTimeFormatter_Ptr {
    pub ptr_: shared_ptr_RelativeDateTimeFormatter,
}

impl rt::Destroy for Managed_RelativeDateTimeFormatter_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_RelativeDateTimeFormatter_Ptr) {
        Managed_RelativeDateTimeFormatter_Ptr::dtor(this)
    }
}

impl Managed_RelativeDateTimeFormatter_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_RelativeDateTimeFormatter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_SimpleDateFormat_Ptr {
    pub ptr_: shared_ptr_SimpleDateFormat,
}

impl rt::Destroy for Managed_SimpleDateFormat_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_SimpleDateFormat_Ptr) { Managed_SimpleDateFormat_Ptr::dtor(this) }
}

impl Managed_SimpleDateFormat_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_SimpleDateFormat::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_LocalizedNumberFormatter_Ptr {
    pub ptr_: shared_ptr_LocalizedNumberFormatter,
}

impl rt::Destroy for Managed_LocalizedNumberFormatter_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_LocalizedNumberFormatter_Ptr) {
        Managed_LocalizedNumberFormatter_Ptr::dtor(this)
    }
}

impl Managed_LocalizedNumberFormatter_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_LocalizedNumberFormatter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_FutexManagedObjectWaitList_Ptr {
    pub ptr_: shared_ptr_FutexManagedObjectWaitList,
}

impl rt::Destroy for Managed_FutexManagedObjectWaitList_Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_FutexManagedObjectWaitList_Ptr) {
        Managed_FutexManagedObjectWaitList_Ptr::dtor(this)
    }
}

impl Managed_FutexManagedObjectWaitList_Ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_FutexManagedObjectWaitList::dtor(&raw mut (*this).ptr_); }
}

impl Managed_BreakIterator_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut BreakIterator { (*this).ptr_.get() }
}

impl Managed_Collator_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Collator { (*this).ptr_.get() }
}

impl Managed_ListFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut ListFormatter { (*this).ptr_.get() }
}

impl Managed_Locale_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Locale { (*this).ptr_.get() }
}

impl Managed_RelativeDateTimeFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut RelativeDateTimeFormatter { (*this).ptr_.get() }
}

impl Managed_SimpleDateFormat_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut SimpleDateFormat { (*this).ptr_.get() }
}

impl Managed_LocalizedNumberFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut LocalizedNumberFormatter { (*this).ptr_.get() }
}

impl Managed_FutexManagedObjectWaitList_Ptr {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut FutexManagedObjectWaitList { (*this).ptr_.get() }
}

impl Managed_Collator_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Collator { (*this).ptr_.op_deref() }
}

impl Managed_Locale_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Locale { (*this).ptr_.op_deref() }
}

impl Managed_SimpleDateFormat_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut SimpleDateFormat { (*this).ptr_.op_deref() }
}

impl Managed_LocalizedNumberFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut LocalizedNumberFormatter { (*this).ptr_.op_deref() }

    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut LocalizedNumberFormatter { (*this).ptr_.get() }
}

impl Managed_FutexManagedObjectWaitList_Ptr {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut FutexManagedObjectWaitList { (*this).ptr_.get() }
}

impl Managed_Collator_Ptr {
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_Collator {
        shared_ptr_Collator::__Cr_new_shared_ptr_Collator_ref_876e9((*this).ptr_)
    }
}

impl Managed_SimpleDateFormat_Ptr {
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_SimpleDateFormat {
        shared_ptr_SimpleDateFormat::__Cr_new_shared_ptr_SimpleDateFormat_ref_4fbc9((*this).ptr_)
    }
}

impl Managed_LocalizedNumberFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr_LocalizedNumberFormatter {
        shared_ptr_LocalizedNumberFormatter::__Cr_new_shared_ptr_LocalizedNumberFormatter_ref_5ad93((*this).ptr_)
    }
}

impl Managed_Collator_Ptr {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, p1: *mut rt::c_void) -> bool {
        op_eq_Collator((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl Managed_BreakIterator_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_BreakIterator) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_BreakIterator::__Cr_new_shared_ptr_BreakIterator_ref_2bacf(&raw mut ptr) }
    }
}

impl Managed_Collator_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_Collator) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_Collator::__Cr_new_shared_ptr_Collator_ref_e4325(&raw mut ptr) }
    }
}

impl Managed_ListFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_ListFormatter) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_ListFormatter::__Cr_new_shared_ptr_ListFormatter_ref_6a8fd(&raw mut ptr) }
    }
}

impl Managed_Locale_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_Locale) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_Locale::__Cr_new_shared_ptr_Locale_ref_ed734(&raw mut ptr) }
    }
}

impl Managed_RelativeDateTimeFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_RelativeDateTimeFormatter) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self {
            ptr_: shared_ptr_RelativeDateTimeFormatter::__Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_69cc1(
                &raw mut ptr,
            ),
        }
    }
}

impl Managed_SimpleDateFormat_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_SimpleDateFormat) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr_SimpleDateFormat::__Cr_new_shared_ptr_SimpleDateFormat_ref_cf16a(&raw mut ptr) }
    }
}

impl Managed_LocalizedNumberFormatter_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_LocalizedNumberFormatter) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self {
            ptr_: shared_ptr_LocalizedNumberFormatter::__Cr_new_shared_ptr_LocalizedNumberFormatter_ref_ad9c5(
                &raw mut ptr,
            ),
        }
    }
}

impl Managed_FutexManagedObjectWaitList_Ptr {
    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr_FutexManagedObjectWaitList) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self {
            ptr_: shared_ptr_FutexManagedObjectWaitList::__Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_f8546(
                &raw mut ptr,
            ),
        }
    }
}

impl Managed_DateIntervalFormat {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut DateIntervalFormat {
        (*Self::GetSharedPtrPtr(Self::GetDestructor(this))).get()
    }
}

impl Managed_SimpleDateFormat {
    #[inline(always)]
    pub unsafe fn raw(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut SimpleDateFormat {
        (*Self::GetSharedPtrPtr(Self::GetDestructor(this))).get()
    }
}

impl Managed_BreakIterator {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_BreakIterator_Ptr {
        Managed_BreakIterator_Ptr::new(shared_ptr_BreakIterator::__Cr_new_shared_ptr_BreakIterator_ref_01b6f(
            *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
        ))
    }
}

impl Managed_Collator {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_Collator_Ptr {
        Managed_Collator_Ptr::new(shared_ptr_Collator::__Cr_new_shared_ptr_Collator_ref_876e9(*Self::GetSharedPtrPtr(
            Self::GetDestructor(this),
        )))
    }
}

impl Managed_ListFormatter {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_ListFormatter_Ptr {
        Managed_ListFormatter_Ptr::new(shared_ptr_ListFormatter::__Cr_new_shared_ptr_ListFormatter_ref_8c95a(
            *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
        ))
    }
}

impl Managed_Locale {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_Locale_Ptr {
        Managed_Locale_Ptr::new(shared_ptr_Locale::__Cr_new_shared_ptr_Locale_ref_53b09(*Self::GetSharedPtrPtr(
            Self::GetDestructor(this),
        )))
    }
}

impl Managed_RelativeDateTimeFormatter {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_RelativeDateTimeFormatter_Ptr {
        Managed_RelativeDateTimeFormatter_Ptr::new(
            shared_ptr_RelativeDateTimeFormatter::__Cr_new_shared_ptr_RelativeDateTimeFormatter_ref_726e4(
                *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
            ),
        )
    }
}

impl Managed_SimpleDateFormat {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_SimpleDateFormat_Ptr {
        Managed_SimpleDateFormat_Ptr::new(shared_ptr_SimpleDateFormat::__Cr_new_shared_ptr_SimpleDateFormat_ref_4fbc9(
            *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
        ))
    }
}

impl Managed_LocalizedNumberFormatter {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_LocalizedNumberFormatter_Ptr {
        Managed_LocalizedNumberFormatter_Ptr::new(
            shared_ptr_LocalizedNumberFormatter::__Cr_new_shared_ptr_LocalizedNumberFormatter_ref_5ad93(
                *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
            ),
        )
    }
}

impl Managed_FutexManagedObjectWaitList {
    #[inline(always)]
    pub unsafe fn ptr(this: *mut Self) -> Managed_FutexManagedObjectWaitList_Ptr {
        Managed_FutexManagedObjectWaitList_Ptr::new(
            shared_ptr_FutexManagedObjectWaitList::__Cr_new_shared_ptr_FutexManagedObjectWaitList_ref_cb6fe(
                *Self::GetSharedPtrPtr(Self::GetDestructor(this)),
            ),
        )
    }
}

impl Managed_BreakIterator {
    // Internally this {Foreign} object stores a pointer to a
    // ManagedPtrDestructor, which again stores the std::shared_ptr.
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_88(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_Collator {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_95(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_DateIntervalFormat {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_92(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_ListFormatter {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_89(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_Locale {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_90(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_93(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_SimpleDateFormat {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_91(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_94(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn GetDestructor(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address_87(this as *const Foreign) as *mut ManagedPtrDestructor
    }
}

impl Managed_BreakIterator {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_BreakIterator {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_BreakIterator
    }
}

impl Managed_Collator {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_Collator {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_Collator
    }
}

impl Managed_DateIntervalFormat {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_DateIntervalFormat {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_DateIntervalFormat
    }
}

impl Managed_ListFormatter {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_ListFormatter {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_ListFormatter
    }
}

impl Managed_Locale {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_Locale {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_Locale
    }
}

impl Managed_RelativeDateTimeFormatter {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_RelativeDateTimeFormatter {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_RelativeDateTimeFormatter
    }
}

impl Managed_SimpleDateFormat {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_SimpleDateFormat {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_SimpleDateFormat
    }
}

impl Managed_LocalizedNumberFormatter {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_LocalizedNumberFormatter {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_LocalizedNumberFormatter
    }
}

impl Managed_FutexManagedObjectWaitList {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr_FutexManagedObjectWaitList {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_FutexManagedObjectWaitList
    }
}

// {TrustedManaged<T>} is semantically equivalent to {Managed<T>}, but lives in
// the trusted space. It is thus based on {TrustedForeign} instead of {Foreign}
// and does not need any tagging.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged_BackingStore {
    pub base: TrustedForeign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged_WasmDispatchTableData {
    pub base: TrustedForeign,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged_NativeModule {
    pub base: TrustedForeign,
}

impl TrustedManaged_BackingStore {
    #[inline(always)]
    pub unsafe fn raw(this: *const Self, no_gc: DisallowGarbageCollection) -> *mut BackingStore {
        (*Self::GetSharedPtrPtr(this)).get()
    }
}

impl TrustedManaged_WasmDispatchTableData {
    #[inline(always)]
    pub unsafe fn unsafe_raw(this: *const Self) -> *mut WasmDispatchTableData { (*Self::GetSharedPtrPtr(this)).get() }
}

impl TrustedManaged_NativeModule {
    #[inline(always)]
    pub unsafe fn unsafe_raw(this: *const Self) -> *mut NativeModule { (*Self::GetSharedPtrPtr(this)).get() }
}

impl TrustedManaged_BackingStore {
    // Internally the {TrustedForeign} stores a pointer to the
    // {std::shared_ptr<CppType>}.
    #[inline]
    pub unsafe fn GetSharedPtrPtr(this: *const Self) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr_ as *mut __Cr_shared_ptr_BackingStore_908c5
    }
}

impl TrustedManaged_WasmDispatchTableData {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(this: *const Self) -> *mut shared_ptr_WasmDispatchTableData {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_WasmDispatchTableData
    }
}

impl TrustedManaged_NativeModule {
    #[inline]
    pub unsafe fn GetSharedPtrPtr(this: *const Self) -> *mut shared_ptr_NativeModule {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr_NativeModule
    }
}
