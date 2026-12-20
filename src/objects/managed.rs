// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/managed-inl.h, src/objects/managed.cc, src/objects/managed.h

use crate::include::cppgc::allocation::MakeGarbageCollected_ManagedTypeId_ref;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::{ManagedTypeId, TagRange};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_wasm::WasmStreaming;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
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
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_870b5};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationType, IsSharedAllocationType};
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_aeb07, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_TrustedCast_T_SourceLocation_390_77a4d,
};
use crate::src::objects::foreign::{Foreign, TrustedForeign};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::intl_objects::IcuBreakIteratorWithText;
use crate::src::objects::js_display_names::DisplayNamesInternal;
use crate::src::objects::js_plural_rules_internal::PluralRulesInternal;
use crate::src::objects::js_temporal_objects::{
    TypeIdForManaged_Duration_value_, TypeIdForManaged_Instant_value_, TypeIdForManaged_PlainDateTime_value_,
    TypeIdForManaged_PlainDate_value_, TypeIdForManaged_PlainMonthDay_value_, TypeIdForManaged_PlainTime_value_,
    TypeIdForManaged_PlainYearMonth_value_, TypeIdForManaged_ZonedDateTime_value_,
};
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::union::Union_JSObject_bc8a;
use crate::src::runtime::runtime_test::CodeCacheForTesting;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::kCppGCManagedTag;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable_ManagedResource;
use crate::src::sandbox::isolate::IsolateForPointerCompression;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::WasmDispatchTableData;
use rt::offset_of;

// Include the non-inl header before the rest of the headers.

/// Called by either isolate shutdown or the {ManagedObjectFinalizer} in order
/// to actually delete the shared pointer and decrement the shared refcount.
pub unsafe fn Destructor_BreakIterator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<BreakIterator, *mut BreakIterator>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<BreakIterator, *mut BreakIterator>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Collator(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Collator, *mut Collator>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<Collator, *mut Collator>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DateIntervalFormat(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DateIntervalFormat, *mut DateIntervalFormat>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<DateIntervalFormat, *mut DateIntervalFormat>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ListFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ListFormatter, *mut ListFormatter>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<ListFormatter, *mut ListFormatter>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Locale(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Locale, *mut Locale>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<Locale, *mut Locale>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_RelativeDateTimeFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_SimpleDateFormat(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<SimpleDateFormat, *mut SimpleDateFormat>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<SimpleDateFormat, *mut SimpleDateFormat>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_LocalizedNumberFormatter(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Duration(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Duration, *mut Duration>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<Duration, *mut Duration>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_Instant(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<Instant, *mut Instant>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<Instant, *mut Instant>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainDate(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainDate, *mut PlainDate>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PlainDate, *mut PlainDate>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainDateTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainDateTime, *mut PlainDateTime>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PlainDateTime, *mut PlainDateTime>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainMonthDay(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainMonthDay, *mut PlainMonthDay>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PlainMonthDay, *mut PlainMonthDay>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainTime, *mut PlainTime>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PlainTime, *mut PlainTime>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PlainYearMonth(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PlainYearMonth, *mut PlainYearMonth>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PlainYearMonth, *mut PlainYearMonth>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_ZonedDateTime(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<ZonedDateTime, *mut ZonedDateTime>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<ZonedDateTime, *mut ZonedDateTime>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WasmStreaming(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WasmStreaming, *mut WasmStreaming>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<WasmStreaming, *mut WasmStreaming>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_CodeCacheForTesting(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<CodeCacheForTesting, *mut CodeCacheForTesting>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_BackingStore(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<BackingStore, *mut BackingStore>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<BackingStore, *mut BackingStore>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_DisplayNamesInternal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<DisplayNamesInternal, *mut DisplayNamesInternal>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<DisplayNamesInternal, *mut DisplayNamesInternal>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_FutexManagedObjectWaitList(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_IcuBreakIteratorWithText(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_PluralRulesInternal(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<PluralRulesInternal, *mut PluralRulesInternal>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<PluralRulesInternal, *mut PluralRulesInternal>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_WasmDispatchTableData(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<WasmDispatchTableData, *mut WasmDispatchTableData>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

pub unsafe fn Destructor_NativeModule(ptr: *mut rt::c_void) {
    let shared_ptr_ptr = ptr as *mut shared_ptr<NativeModule, *mut NativeModule>;
    if !shared_ptr_ptr.is_null() {
        shared_ptr::<NativeModule, *mut NativeModule>::dtor(shared_ptr_ptr);
        rt::operator_delete(shared_ptr_ptr as *mut rt::c_void);
    }
}

impl Managed<BreakIterator> {
    /// Create a {Managed>} from an existing {std::shared_ptr} or {std::unique_ptr}
    /// (which will automatically convert to a {std::shared_ptr}).
    pub unsafe fn From_shared_ptr_BreakIterator(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BreakIterator, *mut BreakIterator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<BreakIterator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BreakIterator, *mut BreakIterator>>())
                        as *mut shared_ptr<BreakIterator, *mut BreakIterator>,
                    shared_ptr::<BreakIterator, *mut BreakIterator>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_BreakIterator),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<BreakIterator>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<BreakIterator>>(
                Factory::NewForeign::<88>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<BreakIterator>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<BreakIterator>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<Collator> {
    pub unsafe fn From_shared_ptr_Collator(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Collator, *mut Collator>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Collator>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Collator, *mut Collator>>())
                        as *mut shared_ptr<Collator, *mut Collator>,
                    shared_ptr::<Collator, *mut Collator>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_Collator),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Collator>>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Foreign,
                Managed<Collator>,
            >(
                Factory::NewForeign::<95>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ));
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<Collator>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<Collator>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<DateIntervalFormat> {
    pub unsafe fn From_shared_ptr_DateIntervalFormat(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<DateIntervalFormat, *mut DateIntervalFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<DateIntervalFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<DateIntervalFormat, *mut DateIntervalFormat>>())
                        as *mut shared_ptr<DateIntervalFormat, *mut DateIntervalFormat>,
                    shared_ptr::<DateIntervalFormat, *mut DateIntervalFormat>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_DateIntervalFormat),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<DateIntervalFormat>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<DateIntervalFormat>>(
                Factory::NewForeign::<92>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<DateIntervalFormat>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<DateIntervalFormat>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<ListFormatter> {
    pub unsafe fn From_shared_ptr_ListFormatter(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<ListFormatter, *mut ListFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<ListFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<ListFormatter, *mut ListFormatter>>())
                        as *mut shared_ptr<ListFormatter, *mut ListFormatter>,
                    shared_ptr::<ListFormatter, *mut ListFormatter>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_ListFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<ListFormatter>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<ListFormatter>>(
                Factory::NewForeign::<89>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<ListFormatter>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<ListFormatter>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<Locale> {
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<Locale, *mut Locale>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<Locale>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<Locale, *mut Locale>>())
                        as *mut shared_ptr<Locale, *mut Locale>,
                    shared_ptr::<Locale, *mut Locale>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_Locale),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle =
            DirectHandle::<Managed<Locale>>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Foreign,
                Managed<Locale>,
            >(
                Factory::NewForeign::<90>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ));
        let global_handle = Handle::<Object>::new_T_172::<Managed<Locale>>(
            GlobalHandles::internal_Create_T_19_50ebd::<Managed<Locale>>(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<RelativeDateTimeFormatter> {
    pub unsafe fn From_shared_ptr_RelativeDateTimeFormatter(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<RelativeDateTimeFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>>())
                        as *mut shared_ptr<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>,
                    shared_ptr::<RelativeDateTimeFormatter, *mut RelativeDateTimeFormatter>::__Cr_new_T_8c1f9(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_RelativeDateTimeFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<RelativeDateTimeFormatter>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<RelativeDateTimeFormatter>>(
                Factory::NewForeign::<93>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = Handle::<Object>::new_T_172::<Managed<RelativeDateTimeFormatter>>(
            GlobalHandles::internal_Create_T_19_50ebd::<Managed<RelativeDateTimeFormatter>>(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<SimpleDateFormat> {
    pub unsafe fn From_shared_ptr_SimpleDateFormat(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<SimpleDateFormat, *mut SimpleDateFormat>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<SimpleDateFormat>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<SimpleDateFormat, *mut SimpleDateFormat>>())
                        as *mut shared_ptr<SimpleDateFormat, *mut SimpleDateFormat>,
                    shared_ptr::<SimpleDateFormat, *mut SimpleDateFormat>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_SimpleDateFormat),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<SimpleDateFormat>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<SimpleDateFormat>>(
                Factory::NewForeign::<91>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle =
            Handle::<Object>::new_T_172::<Managed<SimpleDateFormat>>(GlobalHandles::internal_Create_T_19_50ebd::<
                Managed<SimpleDateFormat>,
            >(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ));
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<LocalizedNumberFormatter> {
    pub unsafe fn From_shared_ptr_LocalizedNumberFormatter(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<LocalizedNumberFormatter>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>>())
                        as *mut shared_ptr<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>,
                    shared_ptr::<LocalizedNumberFormatter, *mut LocalizedNumberFormatter>::__Cr_new_T_8c1f9(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_LocalizedNumberFormatter),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<LocalizedNumberFormatter>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<LocalizedNumberFormatter>>(
                Factory::NewForeign::<94>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = Handle::<Object>::new_T_172::<Managed<LocalizedNumberFormatter>>(
            GlobalHandles::internal_Create_T_19_50ebd::<Managed<LocalizedNumberFormatter>>(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl Managed<FutexManagedObjectWaitList> {
    pub unsafe fn From_shared_ptr_FutexManagedObjectWaitList(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>,
        allocation_type: AllocationType,
    ) -> DirectHandle<Managed<FutexManagedObjectWaitList>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(IsSharedAllocationType(allocation_type));
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(
                        size_of::<shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>>(),
                    )
                        as *mut shared_ptr<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>,
                    shared_ptr::<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>::__Cr_new_T_8c1f9(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_FutexManagedObjectWaitList),
                shared,
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
                Isolate::shared_space_isolate(isolate)
            } else {
                isolate
            } as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<Managed<FutexManagedObjectWaitList>>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<Foreign, Managed<FutexManagedObjectWaitList>>(
                Factory::NewForeign::<87>(Isolate::factory(isolate), destructor as usize, allocation_type),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = Handle::<Object>::new_T_172::<Managed<FutexManagedObjectWaitList>>(
            GlobalHandles::internal_Create_T_19_50ebd::<Managed<FutexManagedObjectWaitList>>(
                Isolate::global_handles(isolate),
                handle.internal_op_deref_const_6bcd5(),
            ),
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new_AllocationType(
            handle.internal_op_deref_const_6bcd5().base,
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

impl TrustedManaged<BackingStore> {
    /// Create a {Managed<CppType>} from an existing {std::shared_ptr} or
    /// {std::unique_ptr} (which will implicitly convert to {std::shared_ptr}).
    pub unsafe fn From(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore, *mut BackingStore>,
    ) -> DirectHandle<TrustedManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<BackingStore, *mut BackingStore>>())
                        as *mut shared_ptr<BackingStore, *mut BackingStore>,
                    shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_BackingStore),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<BackingStore>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedForeign, TrustedManaged<BackingStore>>(
                Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            internal_Cast_T_SourceLocation_520_aeb07::<TrustedManaged<BackingStore>>(
                handle.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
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

impl TrustedManaged<WasmDispatchTableData> {
    pub unsafe fn From_shared_ptr_WasmDispatchTableData(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData>,
    ) -> DirectHandle<TrustedManaged<WasmDispatchTableData>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData>>())
                        as *mut shared_ptr<WasmDispatchTableData, *mut WasmDispatchTableData>,
                    shared_ptr::<WasmDispatchTableData, *mut WasmDispatchTableData>::__Cr_new_T_8c1f9(
                        &raw mut shared_ptr,
                    ),
                ) as *mut rt::c_void,
                Some(Destructor_WasmDispatchTableData),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<WasmDispatchTableData>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedForeign, TrustedManaged<WasmDispatchTableData>>(
                Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            internal_Cast_T_SourceLocation_520_aeb07::<TrustedManaged<WasmDispatchTableData>>(
                handle.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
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

impl TrustedManaged<NativeModule> {
    pub unsafe fn From_shared_ptr_NativeModule(
        isolate: *mut Isolate,
        estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule, *mut NativeModule>,
    ) -> DirectHandle<TrustedManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let destructor = rt::new_at(
            Malloced::op_new(size_of::<ManagedPtrDestructor>()) as *mut ManagedPtrDestructor,
            ManagedPtrDestructor::new(
                estimated_size,
                rt::new_at(
                    rt::operator_new(size_of::<shared_ptr<NativeModule, *mut NativeModule>>())
                        as *mut shared_ptr<NativeModule, *mut NativeModule>,
                    shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
                ) as *mut rt::c_void,
                Some(Destructor_NativeModule),
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ),
        );
        ExternalMemoryAccounter::Increase(
            destructor as *mut ExternalMemoryAccounter,
            isolate as *mut crate::include::v8_isolate::Isolate,
            estimated_size,
        );
        let handle = DirectHandle::<TrustedManaged<NativeModule>>::internal_new_T_674_f08ef(
            internal_TrustedCast_T_SourceLocation_390_77a4d::<TrustedForeign, TrustedManaged<NativeModule>>(
                Factory::NewTrustedForeign(Isolate::factory(isolate), destructor as usize),
                SourceLocation::CurrentIfDebug(),
            ),
        );
        let global_handle = GlobalHandles::Create_Tagged_Object(
            Isolate::global_handles(isolate),
            internal_Cast_T_SourceLocation_520_aeb07::<TrustedManaged<NativeModule>>(
                handle.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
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
            TagRange::new(kCppGCManagedTag),
        ) as *mut CppGCManagedWrapper
    }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> usize {
        CppGCManagedWrapper::estimated_size(Self::GetWrapper(this))
    }
}

impl CppGCManaged<Duration> {
    pub unsafe fn Create_shared_ptr_Duration(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Duration, *mut Duration>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Duration>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Duration, *mut Duration>>())
                as *mut shared_ptr<Duration, *mut Duration>,
            shared_ptr::<Duration, *mut Duration>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<Duration>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<Duration>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<Duration>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<Instant> {
    pub unsafe fn Create_shared_ptr_Instant(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<Instant, *mut Instant>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<Instant>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<Instant, *mut Instant>>()) as *mut shared_ptr<Instant, *mut Instant>,
            shared_ptr::<Instant, *mut Instant>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<Instant>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<Instant>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<Instant>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainDate> {
    pub unsafe fn Create_shared_ptr_PlainDate(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDate, *mut PlainDate>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDate>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDate, *mut PlainDate>>())
                as *mut shared_ptr<PlainDate, *mut PlainDate>,
            shared_ptr::<PlainDate, *mut PlainDate>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PlainDate>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PlainDate>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PlainDate>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainDateTime> {
    pub unsafe fn Create_shared_ptr_PlainDateTime(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainDateTime, *mut PlainDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainDateTime, *mut PlainDateTime>>())
                as *mut shared_ptr<PlainDateTime, *mut PlainDateTime>,
            shared_ptr::<PlainDateTime, *mut PlainDateTime>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PlainDateTime>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PlainDateTime>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PlainDateTime>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainMonthDay> {
    pub unsafe fn Create_shared_ptr_PlainMonthDay(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainMonthDay, *mut PlainMonthDay>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainMonthDay>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainMonthDay, *mut PlainMonthDay>>())
                as *mut shared_ptr<PlainMonthDay, *mut PlainMonthDay>,
            shared_ptr::<PlainMonthDay, *mut PlainMonthDay>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PlainMonthDay>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PlainMonthDay>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PlainMonthDay>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainTime> {
    pub unsafe fn Create_shared_ptr_PlainTime(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainTime, *mut PlainTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainTime, *mut PlainTime>>())
                as *mut shared_ptr<PlainTime, *mut PlainTime>,
            shared_ptr::<PlainTime, *mut PlainTime>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PlainTime>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PlainTime>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PlainTime>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PlainYearMonth> {
    pub unsafe fn Create_shared_ptr_PlainYearMonth(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PlainYearMonth, *mut PlainYearMonth>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PlainYearMonth>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PlainYearMonth, *mut PlainYearMonth>>())
                as *mut shared_ptr<PlainYearMonth, *mut PlainYearMonth>,
            shared_ptr::<PlainYearMonth, *mut PlainYearMonth>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PlainYearMonth>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PlainYearMonth>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PlainYearMonth>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<ZonedDateTime> {
    pub unsafe fn Create_shared_ptr_ZonedDateTime(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<ZonedDateTime, *mut ZonedDateTime>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<ZonedDateTime>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<ZonedDateTime, *mut ZonedDateTime>>())
                as *mut shared_ptr<ZonedDateTime, *mut ZonedDateTime>,
            shared_ptr::<ZonedDateTime, *mut ZonedDateTime>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<ZonedDateTime>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<ZonedDateTime>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<ZonedDateTime>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<WasmStreaming> {
    pub unsafe fn Create_shared_ptr_WasmStreaming(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<WasmStreaming, *mut WasmStreaming>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<WasmStreaming>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<WasmStreaming, *mut WasmStreaming>>())
                as *mut shared_ptr<WasmStreaming, *mut WasmStreaming>,
            shared_ptr::<WasmStreaming, *mut WasmStreaming>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<WasmStreaming>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<WasmStreaming>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<WasmStreaming>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<CodeCacheForTesting> {
    pub unsafe fn Create_shared_ptr_CodeCacheForTesting(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<CodeCacheForTesting>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting>>())
                as *mut shared_ptr<CodeCacheForTesting, *mut CodeCacheForTesting>,
            shared_ptr::<CodeCacheForTesting, *mut CodeCacheForTesting>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<CodeCacheForTesting>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<CodeCacheForTesting>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<CodeCacheForTesting>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<BackingStore> {
    pub unsafe fn Create_shared_ptr_BackingStore(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<BackingStore, *mut BackingStore>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<BackingStore>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<BackingStore, *mut BackingStore>>())
                as *mut shared_ptr<BackingStore, *mut BackingStore>,
            shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<BackingStore>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<BackingStore>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<BackingStore>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn UpdateEstimatedSize(this: *mut Self, new_estimated_size: usize, isolate: *mut Isolate) {
        CppGCManagedWrapper::UpdateEstimatedSize(
            CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase),
            new_estimated_size,
            isolate,
        );
    }
}

impl CppGCManaged<DisplayNamesInternal> {
    pub unsafe fn Create_shared_ptr_DisplayNamesInternal(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<DisplayNamesInternal, *mut DisplayNamesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<DisplayNamesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<DisplayNamesInternal, *mut DisplayNamesInternal>>())
                as *mut shared_ptr<DisplayNamesInternal, *mut DisplayNamesInternal>,
            shared_ptr::<DisplayNamesInternal, *mut DisplayNamesInternal>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<DisplayNamesInternal>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<DisplayNamesInternal>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<DisplayNamesInternal>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<IcuBreakIteratorWithText> {
    pub unsafe fn Create_shared_ptr_IcuBreakIteratorWithText(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<IcuBreakIteratorWithText>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>>())
                as *mut shared_ptr<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>,
            shared_ptr::<IcuBreakIteratorWithText, *mut IcuBreakIteratorWithText>::__Cr_new_T_8c1f9(
                &raw mut shared_ptr,
            ),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<IcuBreakIteratorWithText>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<IcuBreakIteratorWithText>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<IcuBreakIteratorWithText>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<PluralRulesInternal> {
    pub unsafe fn Create_shared_ptr_PluralRulesInternal(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<PluralRulesInternal, *mut PluralRulesInternal>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<PluralRulesInternal>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<PluralRulesInternal, *mut PluralRulesInternal>>())
                as *mut shared_ptr<PluralRulesInternal, *mut PluralRulesInternal>,
            shared_ptr::<PluralRulesInternal, *mut PluralRulesInternal>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<PluralRulesInternal>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<PluralRulesInternal>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<PluralRulesInternal>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl CppGCManaged<NativeModule> {
    pub unsafe fn Create_shared_ptr_NativeModule(
        isolate: *mut Isolate,
        mut estimated_size: usize,
        mut shared_ptr: shared_ptr<NativeModule, *mut NativeModule>,
        allocation_type: AllocationType,
    ) -> Handle<CppGCManaged<NativeModule>> {
        let _shared_ptr = rt::guard(&raw mut shared_ptr);
        let mut shared_ptr_ptr = rt::new_at(
            rt::operator_new(size_of::<shared_ptr<NativeModule, *mut NativeModule>>())
                as *mut shared_ptr<NativeModule, *mut NativeModule>,
            shared_ptr::<NativeModule, *mut NativeModule>::__Cr_new_T_8c1f9(&raw mut shared_ptr),
        );
        let destructor = MakeGarbageCollected_ManagedTypeId_ref::<NativeModule>(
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
        let raw =
            Factory::NewCppGCManagedBase(Isolate::factory(isolate), allocation_type).internal_op_deref_const_a21ff();
        HeapObject::WriteLazilyInitializedCppHeapPointerField(
            raw.op_arrow() as *mut HeapObject,
            offset_of!(CppGCManagedBase, cpp_gc_wrapper_),
            IsolateForPointerCompression::new_Isolate(isolate),
            destructor as usize,
            kCppGCManagedTag,
        );
        WriteBarrier::ForCppHeapPointer(
            internal_Tagged_351e1::<Union_JSObject_bc8a, Tagged_HeapObject>::internal_new_T_674_418ab::<CppGCManagedBase>(
                raw,
            ),
            HeapObject::RawCppHeapPointerField(
                raw.op_arrow() as *const HeapObject,
                offset_of!(CppGCManagedBase, cpp_gc_wrapper_) as i32,
            ),
            destructor as *mut rt::c_void,
        );
        internal_handle_T_Isolate_ptr_72_3c72b::<CppGCManaged<NativeModule>>(
            internal_Cast_T_SourceLocation_520_d1ea1::<CppGCManagedBase, CppGCManaged<NativeModule>>(
                raw,
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        )
    }
}

impl<CppType: Copy> CppGCManaged<CppType> {
    #[inline]
    pub unsafe fn ptr<const N: u32>(this: *const Self) -> CppGCManaged_Ptr<CppType> {
        CppGCManaged_Ptr::<CppType>::new_T(Self::get::<N>(this))
    }

    #[inline]
    pub unsafe fn raw<const N: u32>(
        this: *const Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *mut CppType {
        (*Self::GetSharedPtr::<N>(this)).get()
    }

    #[inline]
    pub unsafe fn get<const N: u32>(this: *const Self) -> shared_ptr<CppType, *mut CppType> {
        shared_ptr::<CppType, *mut CppType>::__Cr_new_T_d58d3(*Self::GetSharedPtr::<N>(this))
    }

    #[inline]
    pub unsafe fn GetSharedPtr<const N: u32>(this: *const Self) -> *mut shared_ptr<CppType, *mut CppType> {
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        let _cmp = base_CmpEQImpl_T_T_424_870b5(CppGCManagedWrapper::type_id(wrapper), N);
        rt::check!(_cmp, V8_Fatal, c"wrapper->type_id() == TypeIdForManaged<CppType>::value");
        CppGCManagedWrapper::shared_ptr_ptr(wrapper) as *mut shared_ptr<CppType, *mut CppType>
    }

    pub unsafe fn SetManagedObject<const N: u32>(
        this: *mut Self,
        mut new_managed: shared_ptr<CppType, *mut CppType>,
        isolate: *mut Isolate,
        new_estimated_size: usize,
    ) {
        let _new_managed = rt::guard(&raw mut new_managed);
        let wrapper = CppGCManagedBase::GetWrapper(this as *const CppGCManagedBase);
        shared_ptr::<CppType, *mut CppType>::__Cr_op_assign_T_9eac1(
            Self::GetSharedPtr::<N>(this),
            &raw mut new_managed,
        );
        CppGCManagedWrapper::UpdateEstimatedSize(wrapper, new_estimated_size, isolate);
    }
}

/// Called by the GC in its second pass when a Managed<CppType> is
/// garbage collected.
pub unsafe fn ManagedObjectFinalizerSecondPass(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let destructor = WeakCallbackInfo::<(), rt::c_void>::GetParameter(data) as *mut ManagedPtrDestructor;
    let isolate = WeakCallbackInfo::<(), rt::c_void>::GetIsolate(data) as *mut Isolate;
    Isolate::UnregisterManagedPtrDestructor(isolate, destructor);
    rt::known((*destructor).destructor_)((*destructor).shared_ptr_ptr_);
    let accounter_isolate: *mut Isolate =
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*destructor).shared_) {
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

pub unsafe fn ManagedObjectFinalizer(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let destructor = WeakCallbackInfo::<(), rt::c_void>::GetParameter(data) as *mut ManagedPtrDestructor;
    GlobalHandles::Destroy((*destructor).global_handle_location_);
    // We need to do the main work as a second pass callback because
    // it can trigger garbage collection. The first pass callbacks
    // are not allowed to invoke V8 API.
    WeakCallbackInfo::<(), rt::c_void>::SetSecondPassCallback(data, Some(ManagedObjectFinalizerSecondPass));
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

// Mechanism for associating an ExternalPointerTag with a C++ type that is
// referenced via a Managed. Every such C++ type must have a unique
// ExternalPointerTag to ensure type-safe access to the external object.
//
// This mechanism supports two ways of associating tags with types:
//
// 1. By adding a 'static constexpr ExternalPointerTag kManagedTag` field to
//    the C++ class (preferred for C++ types defined in V8 code):
//
//      class MyCppClass {
//       public:
//        static constexpr ExternalPointerTag kManagedTag = kMyCppClassTag;
//        ...;
//
// 2. Through the ASSIGN_EXTERNAL_POINTER_TAG_FOR_MANAGED macro, which uses
//    template specialization (necessary for C++ types defined outside of V8):
//
//      ASSIGN_EXTERNAL_POINTER_TAG_FOR_MANAGED(MyCppClass, kMyCppClassTag)
//
//    Note that the struct created by this macro must be visible when the
//    Managed<CppType> is used. In particular, there may be issues if the
//    CppType is only forward declared and the respective header isn't included.
//    Note also that this macro must be used inside the v8::internal namespace.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManagedWrapper {
    pub type_id_: ManagedTypeId,
    pub estimated_size_: usize,
    pub shared_ptr_ptr_: *mut rt::c_void,
    pub destructor_: Option<unsafe fn(*mut rt::c_void)>,
    pub isolate_: *mut crate::include::v8_isolate::Isolate,
    pub isolate_alive_token_: shared_ptr<bool, *mut bool>,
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
        mut isolate_alive_token: shared_ptr<bool, *mut bool>,
    ) {
        let _isolate_alive_token = rt::guard(&raw mut isolate_alive_token);
        (*this).type_id_ = type_id;
        (*this).estimated_size_ = estimated_size;
        (*this).shared_ptr_ptr_ = shared_ptr_ptr;
        (*this).destructor_ = destructor;
        (*this).isolate_ = isolate;
        (*this).isolate_alive_token_ = shared_ptr::<bool, *mut bool>::__Cr_new_T_8c1f9(&raw mut isolate_alive_token);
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
        shared_ptr::<bool, *mut bool>::dtor(&raw mut (*this).isolate_alive_token_);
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
pub struct CppGCManaged<CppType> {
    pub base: CppGCManagedBase,
    pub _of: std::marker::PhantomData<CppType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppGCManaged_Ptr<CppType> {
    pub ptr_: shared_ptr<CppType, *mut CppType>,
}

impl<CppType: Copy> rt::Destroy for CppGCManaged_Ptr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppGCManaged_Ptr<CppType>) { CppGCManaged_Ptr::<CppType>::dtor(this) }
}

impl<CppType: Copy> CppGCManaged_Ptr<CppType> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr::<CppType, *mut CppType>::dtor(&raw mut (*this).ptr_); }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { ptr_: shared_ptr::<CppType, *mut CppType>::__Cr_new_2f63b() } }

    #[inline(always)]
    pub unsafe fn new_Ptr_ref(other: *mut Self) -> Self {
        Self { ptr_: shared_ptr::<CppType, *mut CppType>::__Cr_new_T_8c1f9(&raw mut (*other).ptr_) }
    }

    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        shared_ptr::<CppType, *mut CppType>::__Cr_op_assign_T_9eac1(&raw mut (*this).ptr_, &raw mut (*other).ptr_);
        this
    }

    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CppType { (*this).ptr_.get() }

    #[inline(always)]
    pub unsafe fn op_arrow_const(self) -> *const CppType { self.ptr_.get() }

    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CppType { (*this).ptr_.op_deref() }

    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut CppType { (*this).ptr_.get() }

    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_0c017(this: *mut Self) -> shared_ptr<CppType, *mut CppType> {
        shared_ptr::<CppType, *mut CppType>::__Cr_new_T_d58d3((*this).ptr_)
    }

    #[inline(always)]
    pub unsafe fn internal_as_shared_ptr_8cdcb(this: *mut Self) -> shared_ptr<CppType, *mut CppType> {
        shared_ptr::<CppType, *mut CppType>::__Cr_new_T_8c1f9(&raw mut (*this).ptr_)
    }

    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<CppType>((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline(always)]
    pub unsafe fn new_T(mut ptr: shared_ptr<CppType, *mut CppType>) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr::<CppType, *mut CppType>::__Cr_new_T_8c1f9(&raw mut ptr) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManaged<CppType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<CppType>,
}

impl TypeIdForManaged<WasmStreaming> {
    pub const internal_value_0d20c: ManagedTypeId = WasmStreaming::kTypeID;
}

pub static TypeIdForManaged_WasmStreaming_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<WasmStreaming>::internal_value_0d20c);

impl TypeIdForManaged<CodeCacheForTesting> {
    pub const internal_value_68ca9: ManagedTypeId = CodeCacheForTesting::kTypeID;
}

pub static TypeIdForManaged_CodeCacheForTesting_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<CodeCacheForTesting>::internal_value_68ca9);

impl TypeIdForManaged<BackingStore> {
    pub const internal_value_5c5bd: ManagedTypeId = BackingStore::kTypeID;
}

pub static TypeIdForManaged_BackingStore_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<BackingStore>::internal_value_5c5bd);

impl TypeIdForManaged<DisplayNamesInternal> {
    pub const internal_value_95d6c: ManagedTypeId = DisplayNamesInternal::kTypeID;
}

pub static TypeIdForManaged_DisplayNamesInternal_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<DisplayNamesInternal>::internal_value_95d6c);

impl TypeIdForManaged<IcuBreakIteratorWithText> {
    pub const internal_value_a8327: ManagedTypeId = IcuBreakIteratorWithText::kTypeID;
}

pub static TypeIdForManaged_IcuBreakIteratorWithText_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<IcuBreakIteratorWithText>::internal_value_a8327);

impl TypeIdForManaged<PluralRulesInternal> {
    pub const internal_value_85b6d: ManagedTypeId = PluralRulesInternal::kTypeID;
}

pub static TypeIdForManaged_PluralRulesInternal_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<PluralRulesInternal>::internal_value_85b6d);

impl TypeIdForManaged<NativeModule> {
    pub const internal_value_51f52: ManagedTypeId = NativeModule::kTypeID;
}

pub static TypeIdForManaged_NativeModule_value_: rt::Const<ManagedTypeId> =
    rt::Const::new(TypeIdForManaged::<NativeModule>::internal_value_51f52);

/// Implements a doubly-linked lists of destructors for the isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedPtrDestructor {
    pub base: ExternalPointerTable_ManagedResource,
    /// Estimated size of external memory associated with the managed object.
    /// This is used to adjust the garbage collector's heuristics upon
    /// allocation and deallocation of a managed object.
    pub estimated_size_: usize,
    pub prev_: *mut ManagedPtrDestructor,
    pub next_: *mut ManagedPtrDestructor,
    pub shared_ptr_ptr_: *mut rt::c_void,
    pub destructor_: Option<unsafe fn(*mut rt::c_void)>,
    pub shared_: StrongAlias<SharedFlagTag, bool>,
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
        shared: StrongAlias<SharedFlagTag, bool>,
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

/// The use of {Managed<T>} is deprecated. Use {CppGCManaged<T>} instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed<CppType> {
    pub base: Foreign,
    pub _of: std::marker::PhantomData<CppType>,
}

/// Exposes the underlying C++ object and keeps the ref counter incremented.
///
/// Usage examples:
///
///   managed1.ptr()->DoStuff();  // `Ptr` lives till end of full-expression
///
///   ReadFrom(*managed2.ptr());  // ditto
///
///   Managed<T>::Ptr ptr = managed3.ptr();  // kept for multiple statements
///   ReadFrom(*ptr);
///   WriteTo(ptr.raw());
///
/// Note: it's generally unsafe to dereference the raw pointer after the `Ptr`
/// went out of scope and GC happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Managed_Ptr<CppType> {
    pub ptr_: shared_ptr<CppType, *mut CppType>,
}

impl<CppType: Copy> rt::Destroy for Managed_Ptr<CppType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Managed_Ptr<CppType>) { Managed_Ptr::<CppType>::dtor(this) }
}

impl<CppType: Copy> Managed_Ptr<CppType> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr::<CppType, *mut CppType>::dtor(&raw mut (*this).ptr_); }

    #[inline(always)]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CppType { (*this).ptr_.get() }

    #[inline(always)]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CppType { (*this).ptr_.op_deref() }

    #[inline(always)]
    pub unsafe fn raw(this: *mut Self) -> *mut CppType { (*this).ptr_.get() }

    /// Only use these when necessary, since unlike `std::shared_ptr` the `Ptr`
    /// class uses "lifetimebound" annotations for static analysis.
    #[inline(always)]
    pub unsafe fn as_shared_ptr(this: *mut Self) -> shared_ptr<CppType, *mut CppType> {
        shared_ptr::<CppType, *mut CppType>::__Cr_new_T_d58d3((*this).ptr_)
    }

    #[inline(always)]
    pub unsafe fn new(mut ptr: shared_ptr<CppType, *mut CppType>) -> Self {
        let _ptr = rt::guard(&raw mut ptr);
        Self { ptr_: shared_ptr::<CppType, *mut CppType>::__Cr_new_T_8c1f9(&raw mut ptr) }
    }
}

impl Managed_Ptr<Collator> {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, p1: *mut rt::c_void) -> bool {
        __Cr_op_eq_T_mutrtcvoid_1005_5d793::<Collator>((*this).ptr_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl<CppType: Copy> Managed<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens; prefer `ptr()` unless on performance-critical code
    /// paths.
    #[inline(always)]
    pub unsafe fn raw<const N: u16>(
        this: *mut Self,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> *mut CppType {
        (*Self::GetSharedPtrPtr(Self::GetDestructor::<N>(this))).get()
    }

    /// Get the wrapper that exposes access to the C++ object.
    ///
    /// The wrapper keeps the ref counter incremented, guaranteeing that the C++
    /// object stays alive even if our Foreign gets corrupted by an in-sandbox
    /// corruption and collected by GC.
    #[inline(always)]
    pub unsafe fn ptr<const N: u16>(this: *mut Self) -> Managed_Ptr<CppType> {
        Managed_Ptr::<CppType>::new(shared_ptr::<CppType, *mut CppType>::__Cr_new_T_d58d3(*Self::GetSharedPtrPtr(
            Self::GetDestructor::<N>(this),
        )))
    }

    /// Internally this {Foreign} object stores a pointer to a
    /// ManagedPtrDestructor, which again stores the std::shared_ptr.
    #[inline]
    pub unsafe fn GetDestructor<const N: u16>(this: *const Self) -> *mut ManagedPtrDestructor {
        Foreign::foreign_address::<N>(this as *const Foreign) as *mut ManagedPtrDestructor
    }

    #[inline]
    pub unsafe fn GetSharedPtrPtr(destructor: *mut ManagedPtrDestructor) -> *mut shared_ptr<CppType, *mut CppType> {
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr<CppType, *mut CppType>
    }
}

/// {TrustedManaged<T>} is semantically equivalent to {Managed<T>}, but lives in
/// the trusted space. It is thus based on {TrustedForeign} instead of {Foreign}
/// and does not need any tagging.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedManaged<CppType> {
    pub base: TrustedForeign,
    pub _of: std::marker::PhantomData<CppType>,
}

impl<CppType: Copy> TrustedManaged<CppType> {
    /// Get a raw pointer to the C++ object. The returned pointer is only valid as
    /// long as no GC happens.
    #[inline(always)]
    pub unsafe fn raw(this: *const Self, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *mut CppType {
        (*Self::GetSharedPtrPtr(this)).get()
    }

    /// Get a raw pointer to the C++ object without a DisallowGarbageCollection
    /// scope. The caller must ensure that the TrustedManaged object stays alive
    /// while the returned pointer is in use.
    #[inline(always)]
    pub unsafe fn unsafe_raw(this: *const Self) -> *mut CppType { (*Self::GetSharedPtrPtr(this)).get() }

    /// Internally the {TrustedForeign} stores a pointer to the
    /// {std::shared_ptr<CppType>}.
    #[inline]
    pub unsafe fn GetSharedPtrPtr(this: *const Self) -> *mut shared_ptr<CppType, *mut CppType> {
        let destructor = TrustedForeign::foreign_address(this as *const TrustedForeign) as *mut ManagedPtrDestructor;
        (*destructor).shared_ptr_ptr_ as *mut shared_ptr<CppType, *mut CppType>
    }
}
