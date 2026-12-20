// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/shared-strings-unittest.cc

use crate::instance_types;
use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase};
use crate::include::v8_platform::{Platform, TaskRunner, Task_vtable};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1134_31134, __Cr_unique_ptr_8ce7_76073c4e62888ce7, __Cr_unique_ptr_9dcf_69dcf,
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_0f83, unique_ptr_105a, unique_ptr_2a90, unique_ptr_9ff3,
    unique_ptr_Allocator, unique_ptr_b055, unique_ptr_b493, unique_ptr_b7c3, unique_ptr_d7d3, unique_ptr_f796,
    unique_ptr_u16_array,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_158c};
use crate::lib::__vector::vector::{vector_Handle_FixedArray, vector_OneByteResource_ptr, vector_TwoByteResource_ptr};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_74a09, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{OneByteVector, base_VectorOf_T_usize_249_a1b3f, base_Vector_02473, base_Vector_d161b};
use crate::src::common::globals::{AllocationHint, allocation_type, garbage_collection_reason, garbage_collector};
use crate::src::copies::base::logging::CmpNEImpl_3cd4;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, FlagValues, v8_flags};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_tracer::{GCTracer, gc_tracer_marking_type};
use crate::src::heap::heap::{
    ConservativePinningScope, DisableConservativeStackScanningScopeForTesting, Heap, complete_sweeping_reason,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GlobalSafepoint, SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::heap_object::{
    HeapObject, IsConsString, IsExternalString_Tagged_HeapObject, IsInternalizedString_Tagged_HeapObject,
    IsSlicedString_Tagged_HeapObject,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{InternalizedString, StringShape, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::utils::allocation::{StrDup, internal_DeleteArray_T_63_a7703};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_WakeupTask_0;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1cf3b, __Cr_source_location___impl_value_271d2,
    __Cr_source_location___impl_value_3ba5c, __Cr_source_location___impl_value_5d811,
    __Cr_source_location___impl_value_64752, __Cr_source_location___impl_value_9bf2c,
    __Cr_source_location___impl_value_cc196, __Cr_source_location___impl_value_e045a,
    __Cr_source_location___impl_value_ecef7,
};
use crate::test_::unittests::copies::src::base::unique_array::UniqueCopyOf_Vector_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_SharedStringsTest;
use crate::test_::unittests::heap::heap_utils::{
    ForceEvacuationCandidate, HeapInternalsBase, InvokeMajorGC, InvokeMinorGC,
    ManualEvacuationCandidatesSelectionScope, ManualGCScope,
};
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub save_flags_: SaveFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest),
    pub delete: unsafe fn(*mut SharedStringsTest),
    pub SetUp: unsafe fn(*mut SharedStringsTest),
    pub TearDown: unsafe fn(*mut SharedStringsTest),
    pub TestBody: unsafe fn(*mut SharedStringsTest),
    pub Setup: unsafe fn(*mut SharedStringsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_VTABLE: rt::Const<(rt::VTable<SharedStringsTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedStringsTest_vtable {
            destroy: SharedStringsTest::dtor,
            delete: |p0| unsafe {
                SharedStringsTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SharedStringsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const SharedStringsTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SharedStringsTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

/// Some tests in this file allocate two Isolates in the same thread to directly
/// test shared string behavior. Because both are considered running, when
/// disposing these Isolates, one must be parked to not cause a deadlock in the
/// shared heap verification that happens on client Isolate disposal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateParkOnDisposeWrapper {
    pub isolate: *mut Isolate,
    pub isolate_to_park: *mut Isolate,
}

impl rt::Destroy for IsolateParkOnDisposeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateParkOnDisposeWrapper) { IsolateParkOnDisposeWrapper::dtor(this) }
}

impl IsolateParkOnDisposeWrapper {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, isolate_to_park: *mut Isolate) -> Self {
        Self { isolate, isolate_to_park }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let main_isolate = crate::src::execution::isolate::Isolate::main_thread_local_isolate(
            (*this).isolate_to_park as *mut crate::src::execution::isolate::Isolate,
        );
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_70d99(
            main_isolate,
            IsolateParkOnDisposeWrapper_dtor_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateParkOnDisposeWrapper_dtor_Lambda {
    pub this_: *mut IsolateParkOnDisposeWrapper,
}

impl IsolateParkOnDisposeWrapper_dtor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Isolate::Dispose((*(*this).this_).isolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiClientIsolateTest {
    pub main_isolate_: *mut Isolate,
    pub main_isolate_wakeup_counter_: i32,
}

impl rt::Destroy for MultiClientIsolateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiClientIsolateTest) { MultiClientIsolateTest::dtor(this) }
}

impl MultiClientIsolateTest {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        let this = Self { main_isolate_: Isolate::New(create_params), main_isolate_wakeup_counter_: 0 };
        crate::src::execution::isolate::Isolate::Enter(Self::i_main_isolate(&raw const this));
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::src::execution::isolate::Isolate::Exit(Self::i_main_isolate(this));
        Isolate::Dispose((*this).main_isolate_);
    }

    #[inline]
    pub unsafe fn main_isolate(this: *const Self) -> *mut Isolate { (*this).main_isolate_ }

    #[inline]
    pub unsafe fn i_main_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).main_isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn main_isolate_wakeup_counter(this: *mut Self) -> *mut i32 {
        &raw mut (*this).main_isolate_wakeup_counter_
    }

    #[inline]
    pub unsafe fn NewClientIsolate(this: *mut Self) -> *mut Isolate {
        rt::check!(!(*this).main_isolate_.is_null(), V8_Fatal, c"(main_isolate_) != nullptr");
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        Isolate::New(create_params)
    }
}

pub unsafe fn CollectSharedGarbage(heap: *mut Heap) {
    Heap::CollectGarbageShared(heap, Heap::main_thread_local_heap(heap), garbage_collection_reason::kTesting);
}

pub unsafe fn CreateSharedOneByteString(
    isolate: *mut crate::src::execution::isolate::Isolate,
    factory: *mut Factory,
    length: i32,
    internalize: bool,
) -> pair_158c {
    let ascii = rt::operator_new(rt::array_size::<i8>(length.wrapping_add(1) as usize, 0)) as *mut i8;
    // Don't make single character strings, which will end up deduplicating to
    // an RO string and mess up the string table hit test.
    let _cmp = CmpGTImpl_i32_i32(length, 1);
    rt::check!(_cmp, V8_Fatal, c"length > 1");
    for j in 0..length {
        *ascii.offset(j as isize) = b'a' as i8;
    }
    *ascii.offset(length as isize) = 0;
    let mut internalized = MaybeHandle::<String_>::new();
    if internalize {
        // When testing concurrent string table hits, pre-internalize a string
        // of the same contents so all subsequent internalizations are hits.
        internalized = MaybeHandle::<String_>::new_T_39::<String_>(Factory::InternalizeString_String_(
            factory,
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                ascii,
                allocation_type::kYoung,
            ),
        ));
        rt::check!(
            IsInternalizedString_Tagged_HeapObject(internalized.ToHandleChecked().internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsInternalizedString(*internalized.ToHandleChecked())"
        );
    }
    let string = String_::Share_String__Handle(
        isolate,
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            ascii,
            allocation_type::kOld,
        ),
    );
    if !ascii.is_null() {
        rt::operator_delete(ascii as *mut rt::c_void);
    }
    rt::check!(String_::IsShared(string.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"string->IsShared()");
    Name::EnsureHash(string.internal_op_arrow_const_e867b().op_arrow() as *mut Name);
    pair_158c::new_Handle_String__e387(__Cr_make_pair_T_T_525_9be21::<Handle<String_>, MaybeHandle<String_>>(
        string,
        internalized,
    ))
}

pub unsafe fn CheckSharedStringIsEqualCopy(shared: DirectHandle<String_>, original: DirectHandle<String_>) {
    rt::check!(
        String_::IsShared(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"shared->IsShared()"
    );
    rt::check!(
        String_::Equals(
            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            original.internal_op_deref_const_6bcd5()
        ),
        V8_Fatal,
        c"shared->Equals(*original)"
    );
    let _cmp = CmpNEImpl_3cd4(shared.internal_op_deref_const_6bcd5(), original.internal_op_deref_const_6bcd5());
    rt::check!(_cmp, V8_Fatal, c"*shared != *original");
}

pub unsafe fn ShareAndVerify(
    isolate: *mut crate::src::execution::isolate::Isolate,
    string: Handle<String_>,
) -> Handle<String_> {
    let shared = String_::Share_String__Handle(isolate, string);
    rt::check!(String_::IsShared(shared.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"shared->IsShared()");
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource_vtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub IsCacheable: unsafe fn(*const OneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const OneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const OneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut OneByteResource),
    pub Lock: unsafe fn(*const OneByteResource),
    pub Unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static OneByteResource_VTABLE: rt::Const<(rt::VTable<OneByteResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResource_vtable {
        destroy: OneByteResource::dtor,
        delete: |p0| unsafe {
            OneByteResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: OneByteResource::Dispose,
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));

impl OneByteResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: data, length_: length };
        this.base.base.vptr = &raw const OneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {
        rt::check!(!Self::IsDisposed(this), V8_Fatal, c"!IsDisposed()");
        internal_DeleteArray_T_63_a7703::<i8>((*this).data_);
        (*this).data_ = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn IsDisposed(this: *const Self) -> bool { (*this).data_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteResource {
    pub base: String__ExternalStringResource,
    pub data_: *const u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteResource_vtable {
    pub destroy: unsafe fn(*mut TwoByteResource),
    pub delete: unsafe fn(*mut TwoByteResource),
    pub IsCacheable: unsafe fn(*const TwoByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut TwoByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TwoByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const TwoByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut TwoByteResource),
    pub Lock: unsafe fn(*const TwoByteResource),
    pub Unlock: unsafe fn(*const TwoByteResource),
    pub data: unsafe fn(*const TwoByteResource) -> *const u16,
    pub length: unsafe fn(*const TwoByteResource) -> usize,
}

pub static TwoByteResource_VTABLE: rt::Const<(rt::VTable<TwoByteResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TwoByteResource_vtable {
        destroy: TwoByteResource::dtor,
        delete: |p0| unsafe {
            TwoByteResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: TwoByteResource::Dispose,
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: TwoByteResource::data,
        length: TwoByteResource::length,
    },
},));

impl TwoByteResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *const u16, length: usize) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: data, length_: length };
        this.base.base.vptr = &raw const TwoByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) {
        internal_DeleteArray_T_63_a7703::<u16>((*this).data_);
        (*this).data_ = std::ptr::null::<u16>();
    }

    #[inline]
    pub unsafe fn IsDisposed(this: *const Self) -> bool { (*this).data_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalResourceFactory {
    pub one_byte_resources_: vector_OneByteResource_ptr,
    pub two_byte_resources_: vector_TwoByteResource_ptr,
}

impl rt::Destroy for ExternalResourceFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalResourceFactory) { ExternalResourceFactory::dtor(this) }
}

impl ExternalResourceFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            one_byte_resources_: vector_OneByteResource_ptr::new(),
            two_byte_resources_: vector_TwoByteResource_ptr::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        for res in rt::values(
            vector_OneByteResource_ptr::begin(&raw mut (*this).one_byte_resources_).__i_,
            vector_OneByteResource_ptr::end(&raw mut (*this).one_byte_resources_).__i_,
        ) {
            rt::check!(OneByteResource::IsDisposed(res), V8_Fatal, c"res->IsDisposed()");
            if !res.is_null() {
                ((**(res as *const *const OneByteResource_vtable)).delete)(res);
            }
        }
        for res in rt::values(
            vector_TwoByteResource_ptr::begin(&raw mut (*this).two_byte_resources_).__i_,
            vector_TwoByteResource_ptr::end(&raw mut (*this).two_byte_resources_).__i_,
        ) {
            rt::check!(TwoByteResource::IsDisposed(res), V8_Fatal, c"res->IsDisposed()");
            if !res.is_null() {
                ((**(res as *const *const TwoByteResource_vtable)).delete)(res);
            }
        }
        vector_TwoByteResource_ptr::__Cr_dtor_6810b(&raw mut (*this).two_byte_resources_);
        vector_OneByteResource_ptr::__Cr_dtor_6810b(&raw mut (*this).one_byte_resources_);
    }

    #[inline]
    pub unsafe fn CreateOneByte_usize(
        this: *mut Self,
        data: *const i8,
        length: usize,
        copy: bool,
    ) -> *mut OneByteResource {
        let res = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(if copy { StrDup(data) } else { data }, length),
        );
        Self::Register(this, res);
        res
    }

    #[inline]
    pub unsafe fn CreateOneByte(this: *mut Self, data: *const i8, copy: bool) -> *mut OneByteResource {
        Self::CreateOneByte_usize(this, data, rt::strlen(data), copy)
    }

    #[inline]
    pub unsafe fn CreateTwoByte(this: *mut Self, data: *const u16, length: usize) -> *mut TwoByteResource {
        let res = rt::new_at(
            rt::operator_new(size_of::<TwoByteResource>()) as *mut TwoByteResource,
            TwoByteResource::new(data, length),
        );
        Self::Register_TwoByteResource_ptr(this, res);
        res
    }

    #[inline]
    pub unsafe fn CreateTwoByte_Vector_u16(
        this: *mut Self,
        mut vector: base_Vector_02473<u16>,
        copy: bool,
    ) -> *mut TwoByteResource {
        if copy {
            {
                rt::temp!(t_1, UniqueArray<u16>);
                rt::temp!(t_2, unique_ptr_u16_array);
                UniqueCopyOf_Vector_u16(t_1.p(), vector);
                *t_2.p() = <UniqueArray<u16>>::base_ReleaseData_a075d(t_1.live());
                vector = base_VectorOf_T_usize_249_a1b3f::<u16>(
                    unique_ptr_u16_array::__Cr_release_abd2b(t_2.live()),
                    vector.size(),
                );
            }
        }
        Self::CreateTwoByte(this, vector.data(), vector.size())
    }

    #[inline]
    pub unsafe fn Register(this: *mut Self, res: *mut OneByteResource) {
        vector_OneByteResource_ptr::__Cr_push_back_T_7444b(&raw mut (*this).one_byte_resources_, res);
    }

    #[inline]
    pub unsafe fn Register_TwoByteResource_ptr(this: *mut Self, res: *mut TwoByteResource) {
        vector_TwoByteResource_ptr::__Cr_push_back_T_7444b(&raw mut (*this).two_byte_resources_, res);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_StringShare_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_StringShare_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_StringShare_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_StringShare_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_StringShare_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_StringShare_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_StringShare_Test),
    pub Setup: unsafe fn(*mut SharedStringsTest_StringShare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_StringShare_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_StringShare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_StringShare_Test_vtable {
        destroy: SharedStringsTest_StringShare_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_StringShare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_StringShare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_StringShare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_StringShare_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<crate::src::execution::isolate::Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut resource_factory = ExternalResourceFactory::new();
        let _resource_factory = rt::guard(&raw mut resource_factory);
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // A longer string so that concatenated to itself, the result is >
        // ConsString::kMinLength.
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = base_Vector_02473::<u16>::new_T_usize(&raw mut raw_two_byte as *mut u16, 3);
        // Strings are flattened then copied if the flatten didn't already create a
        // new copy.

        // Old strings.
        let one_byte_seq = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kOld,
        );
        let two_byte_seq =
            Factory::NewStringFromTwoByte(factory, two_byte.to_Vector_const_u16_u16(), allocation_type::kOld)
                .ToHandleChecked();
        rt::check!(
            !String_::IsShared(one_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_seq->IsShared()"
        );
        rt::check!(
            !String_::IsShared(two_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!two_byte_seq->IsShared()"
        );
        let shared_one_byte =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, one_byte_seq));
        let shared_two_byte =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, two_byte_seq));
        CheckSharedStringIsEqualCopy(shared_one_byte, DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_seq));
        CheckSharedStringIsEqualCopy(shared_two_byte, DirectHandle::<String_>::internal_new_T_674_f08ef(two_byte_seq));
        // Internalized strings.
        let one_byte_seq = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kOld,
        );
        let two_byte_seq =
            Factory::NewStringFromTwoByte(factory, two_byte.to_Vector_const_u16_u16(), allocation_type::kOld)
                .ToHandleChecked();
        rt::check!(
            !String_::IsShared(one_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_seq->IsShared()"
        );
        rt::check!(
            !String_::IsShared(two_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!two_byte_seq->IsShared()"
        );
        let one_byte_intern = Factory::InternalizeString_String_(factory, one_byte_seq);
        let two_byte_intern = Factory::InternalizeString_String_(factory, two_byte_seq);
        rt::check!(
            !String_::IsShared(one_byte_intern.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_intern->IsShared()"
        );
        rt::check!(
            !String_::IsShared(two_byte_intern.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!two_byte_intern->IsShared()"
        );
        let shared_one_byte_intern =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, one_byte_intern));
        let shared_two_byte_intern =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, two_byte_intern));
        CheckSharedStringIsEqualCopy(
            shared_one_byte_intern,
            DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_intern),
        );
        CheckSharedStringIsEqualCopy(
            shared_two_byte_intern,
            DirectHandle::<String_>::internal_new_T_674_f08ef(two_byte_intern),
        );
        // External strings.
        let one_byte_ext = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kOld,
        );
        let two_byte_ext =
            Factory::NewStringFromTwoByte(factory, two_byte.to_Vector_const_u16_u16(), allocation_type::kOld)
                .ToHandleChecked();
        let one_byte_res = ExternalResourceFactory::CreateOneByte(
            &raw mut resource_factory,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            true,
        );
        let two_byte_res = ExternalResourceFactory::CreateTwoByte_Vector_u16(&raw mut resource_factory, two_byte, true);
        rt::check!(
            String_::MakeExternal_ExternalOneByteStringResource_ptr(
                i_isolate,
                DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_ext),
                one_byte_res as *mut String__ExternalOneByteStringResource
            ),
            V8_Fatal,
            c"String::MakeExternal(i_isolate, one_byte_ext, one_byte_res)"
        );
        rt::check!(
            String_::MakeExternal(
                i_isolate,
                DirectHandle::<String_>::internal_new_T_674_f08ef(two_byte_ext),
                two_byte_res as *mut String__ExternalStringResource
            ),
            V8_Fatal,
            c"String::MakeExternal(i_isolate, two_byte_ext, two_byte_res)"
        );
        if FlagValues::always_use_string_forwarding_table.to_bool() {
            Heap::CollectGarbageShared(
                crate::src::execution::isolate::Isolate::heap(i_isolate),
                crate::src::execution::isolate::Isolate::main_thread_local_heap(i_isolate),
                garbage_collection_reason::kTesting,
            );
        }
        rt::check!(
            IsExternalString_Tagged_HeapObject(one_byte_ext.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*one_byte_ext)"
        );
        rt::check!(
            IsExternalString_Tagged_HeapObject(two_byte_ext.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsExternalString(*two_byte_ext)"
        );
        rt::check!(
            !String_::IsShared(one_byte_ext.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_ext->IsShared()"
        );
        rt::check!(
            !String_::IsShared(two_byte_ext.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!two_byte_ext->IsShared()"
        );
        let shared_one_byte =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, one_byte_ext));
        let shared_two_byte =
            DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, two_byte_ext));
        CheckSharedStringIsEqualCopy(shared_one_byte, DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_ext));
        CheckSharedStringIsEqualCopy(shared_two_byte, DirectHandle::<String_>::internal_new_T_674_f08ef(two_byte_ext));
        if !FlagValues::single_generation.to_bool() {
            // Young strings
            let young_one_byte_seq =
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
                    allocation_type::kYoung,
                );
            let young_two_byte_seq =
                Factory::NewStringFromTwoByte(factory, two_byte.to_Vector_const_u16_u16(), allocation_type::kYoung)
                    .ToHandleChecked();
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(
                    young_one_byte_seq.internal_op_deref_const_a21ff().base
                ),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*young_one_byte_seq)"
            );
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(
                    young_two_byte_seq.internal_op_deref_const_a21ff().base
                ),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*young_two_byte_seq)"
            );
            rt::check!(
                !String_::IsShared(young_one_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!young_one_byte_seq->IsShared()"
            );
            rt::check!(
                !String_::IsShared(young_two_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!young_two_byte_seq->IsShared()"
            );
            let shared_one_byte =
                DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, young_one_byte_seq));
            let shared_two_byte =
                DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, young_two_byte_seq));
            CheckSharedStringIsEqualCopy(
                shared_one_byte,
                DirectHandle::<String_>::internal_new_T_674_f08ef(young_one_byte_seq),
            );
            CheckSharedStringIsEqualCopy(
                shared_two_byte,
                DirectHandle::<String_>::internal_new_T_674_f08ef(young_two_byte_seq),
            );
        }
        if !FlagValues::always_use_string_forwarding_table.to_bool() {
            // Thin strings
            let one_byte_seq1 = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
                allocation_type::kYoung,
            );
            let one_byte_seq2 = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
                allocation_type::kYoung,
            );
            rt::check!(
                !String_::IsShared(one_byte_seq1.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!one_byte_seq1->IsShared()"
            );
            rt::check!(
                !String_::IsShared(one_byte_seq2.internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!one_byte_seq2->IsShared()"
            );
            Factory::InternalizeString_String_(factory, one_byte_seq1);
            Factory::InternalizeString_String_(factory, one_byte_seq2);
            rt::check!(
                StringShape::new_Tagged_String_(one_byte_seq2.internal_op_deref_const_a21ff()).IsThin(),
                V8_Fatal,
                c"StringShape(*one_byte_seq2).IsThin()"
            );
            let shared = DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, one_byte_seq2));
            CheckSharedStringIsEqualCopy(shared, DirectHandle::<String_>::internal_new_T_674_f08ef(one_byte_seq2));
        }
        // Cons strings
        let one_byte_seq1 = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kYoung,
        );
        let one_byte_seq2 = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kYoung,
        );
        rt::check!(
            !String_::IsShared(one_byte_seq1.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_seq1->IsShared()"
        );
        rt::check!(
            !String_::IsShared(one_byte_seq2.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_seq2->IsShared()"
        );
        let cons = FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(factory as *mut FactoryBase<Factory>, one_byte_seq1, one_byte_seq2, allocation_type::kYoung).ToHandleChecked();
        rt::check!(!String_::IsShared(cons.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"!cons->IsShared()");
        rt::check!(IsConsString(cons.internal_op_deref_const_a21ff().base), V8_Fatal, c"IsConsString(*cons)");
        let shared = DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, cons));
        CheckSharedStringIsEqualCopy(shared, DirectHandle::<String_>::internal_new_T_674_f08ef(cons));
        // Sliced strings
        let one_byte_seq = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            SharedStringsTest_StringShare_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kYoung,
        );
        rt::check!(
            !String_::IsShared(one_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_seq->IsShared()"
        );
        let sliced = Factory::NewSubString_String__Handle(
            factory,
            one_byte_seq,
            1,
            String_::length(one_byte_seq.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(
            !String_::IsShared(sliced.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!sliced->IsShared()"
        );
        rt::check!(
            IsSlicedString_Tagged_HeapObject(sliced.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"IsSlicedString(*sliced)"
        );
        let shared = DirectHandle::<String_>::internal_new_T_674_f08ef(ShareAndVerify(i_isolate, sliced));
        CheckSharedStringIsEqualCopy(shared, DirectHandle::<String_>::internal_new_T_674_f08ef(sliced));
    }
}

pub static SharedStringsTest_StringShare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_StringShare_Test_test_info_() {
    *SharedStringsTest_StringShare_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StringShare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_d7d3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedStringsTest_StringShare_Test>>(TestFactoryImpl::<
                    SharedStringsTest_StringShare_Test,
                >::internal_new_dad50(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_StringShare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

/// A longer string so that concatenated to itself, the result is >
/// ConsString::kMinLength.
pub static SharedStringsTest_StringShare_Test_TestBody_raw_one_byte: rt::Const<[i8; 56]> =
    rt::Const::new(rt::chars(b"Lorem ipsum dolor sit amet, consectetur adipiscing elit"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedStringInGlobalHandle_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedStringInGlobalHandle_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test),
    pub Setup:
        unsafe fn(*mut SharedStringsTest_SharedStringInGlobalHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_SharedStringInGlobalHandle_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_SharedStringInGlobalHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_SharedStringInGlobalHandle_Test_vtable {
        destroy: SharedStringsTest_SharedStringInGlobalHandle_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_SharedStringInGlobalHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_SharedStringInGlobalHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_SharedStringInGlobalHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_SharedStringInGlobalHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let factory = crate::src::execution::isolate::Isolate::factory(i_isolate);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let shared_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foobar".as_ptr(),
                allocation_type::kSharedOld,
            ),
        );
        rt::check!(
            HeapLayout::InWritableSharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InWritableSharedSpace(*shared_string)"
        );
        let lh_shared_string = Utils::ToLocal_DirectHandle_String_(shared_string);
        let mut gh_shared_string = Global::<crate::include::v8_primitive::String_>::new_Isolate_ptr_T_367(
            MultiClientIsolateTest::main_isolate(&raw const test),
            lh_shared_string,
        );
        let _gh_shared_string = rt::guard(&raw mut gh_shared_string);
        PersistentBase::<crate::include::v8_primitive::String_>::SetWeak(&raw mut gh_shared_string.base);
        InvokeMajorGC(i_isolate);
        rt::check!(!gh_shared_string.base.base.IsEmpty(), V8_Fatal, c"!gh_shared_string.IsEmpty()");
    }
}

pub static SharedStringsTest_SharedStringInGlobalHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_SharedStringInGlobalHandle_Test_test_info_() {
    *SharedStringsTest_SharedStringInGlobalHandle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b055);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedStringInGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    388,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                388,
            ),
            unique_ptr_b055::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedStringsTest_SharedStringInGlobalHandle_Test>>(
                    TestFactoryImpl::<SharedStringsTest_SharedStringInGlobalHandle_Test>::internal_new_f4136(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_SharedStringInGlobalHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WakeupTask {
    pub base: CancelableTask,
    pub wakeup_counter_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WakeupTask_vtable {
    pub destroy: unsafe fn(*mut WakeupTask),
    pub delete: unsafe fn(*mut WakeupTask),
    pub Run: unsafe fn(*mut WakeupTask),
    pub RunInternal: unsafe fn(*mut WakeupTask),
}

pub static WakeupTask_VTABLE: rt::Const<(rt::VTable<WakeupTask_vtable>, rt::VTable<Task_vtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WakeupTask_vtable {
            destroy: WakeupTask::dtor,
            delete: |p0| unsafe {
                WakeupTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| unsafe { CancelableTask::Run(p0 as *mut CancelableTask) },
            RunInternal: WakeupTask::RunInternal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WakeupTask, base.base_Task) as isize),
        type_info: std::ptr::null(),
        slots: Task_vtable {
            destroy: |p0| unsafe {
                WakeupTask::dtor((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_Task)) as *mut WakeupTask)
            },
            delete: |p0| unsafe {
                WakeupTask::dtor((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_Task)) as *mut WakeupTask);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_Task)) as *mut rt::c_void);
            },
            Run: |p0| unsafe {
                CancelableTask::Run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_Task)) as *mut CancelableTask)
            },
        },
    },
));

impl WakeupTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CancelableTask::dtor(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        wakeup_counter: *mut i32,
    ) {
        CancelableTask::ctor(this as *mut CancelableTask, isolate);
        (*this).base.base_Cancelable.vptr = &raw const WakeupTask_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_Task.vptr = &raw const WakeupTask_VTABLE.0.1.slots as *const rt::Table;
        (*this).wakeup_counter_ = wakeup_counter;
    }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn RunInternal(this: *mut Self) {
        *(*this).wakeup_counter_ = (*(*this).wakeup_counter_).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerIsolateThread {
    pub base: Thread,
    pub test_: *mut MultiClientIsolateTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerIsolateThread_vtable {
    pub destroy: unsafe fn(*mut WorkerIsolateThread),
    pub delete: unsafe fn(*mut WorkerIsolateThread),
    pub Run: unsafe fn(*mut WorkerIsolateThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut WorkerIsolateThread),
    pub Dispatch: unsafe fn(*mut WorkerIsolateThread),
}

impl rt::Destroy for WorkerIsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerIsolateThread) { WorkerIsolateThread::dtor(this) }
}

pub static WorkerIsolateThread_VTABLE: rt::Const<(rt::VTable<WorkerIsolateThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkerIsolateThread_vtable {
            destroy: WorkerIsolateThread::dtor,
            delete: |p0| unsafe {
                WorkerIsolateThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: WorkerIsolateThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl WorkerIsolateThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, test: *mut MultiClientIsolateTest) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr = &raw const WorkerIsolateThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let client = MultiClientIsolateTest::NewClientIsolate((*this).test_);
        let i_client = client as *mut crate::src::execution::isolate::Isolate;
        let factory = crate::src::execution::isolate::Isolate::factory(i_client);
        let mut gh_shared_string = Global::<crate::include::v8_primitive::String_>::new();
        let _gh_shared_string = rt::guard(&raw mut gh_shared_string);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(client));
            {
                let _handle_scope = rt::scoped(HandleScope::new(i_client));
                let shared_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        factory as *mut FactoryBase<Factory>,
                        c"foobar".as_ptr(),
                        allocation_type::kSharedOld,
                    ),
                );
                rt::check!(
                    HeapLayout::InWritableSharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
                    V8_Fatal,
                    c"HeapLayout::InWritableSharedSpace(*shared_string)"
                );
                let lh_shared_string = Utils::ToLocal_DirectHandle_String_(shared_string);
                PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut gh_shared_string.base,
                    MultiClientIsolateTest::main_isolate((*this).test_),
                    &raw const lh_shared_string,
                );
                PersistentBase::<crate::include::v8_primitive::String_>::SetWeak(&raw mut gh_shared_string.base);
            }
            {
                // We need to invoke GC without stack, otherwise some objects may
                // survive.
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    crate::src::execution::isolate::Isolate::heap(i_client),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                Heap::CollectGarbageShared(
                    crate::src::execution::isolate::Isolate::heap(i_client),
                    crate::src::execution::isolate::Isolate::main_thread_local_heap(i_client),
                    garbage_collection_reason::kTesting,
                );
            }
        }
        rt::check!(gh_shared_string.base.base.IsEmpty(), V8_Fatal, c"gh_shared_string.IsEmpty()");
        Isolate::Dispose(client);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate((*this).test_),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    MultiClientIsolateTest::i_main_isolate((*this).test_),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_64752.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedStringInClientGlobalHandle_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedStringInClientGlobalHandle_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_SharedStringInClientGlobalHandle_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_SharedStringInClientGlobalHandle_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_SharedStringInClientGlobalHandle_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_SharedStringInClientGlobalHandle_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_SharedStringInClientGlobalHandle_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_SharedStringInClientGlobalHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_SharedStringInClientGlobalHandle_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_SharedStringInClientGlobalHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_SharedStringInClientGlobalHandle_Test_vtable {
        destroy: SharedStringsTest_SharedStringInClientGlobalHandle_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_SharedStringInClientGlobalHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_SharedStringInClientGlobalHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_SharedStringInClientGlobalHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_SharedStringInClientGlobalHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, MultiClientIsolateTest::i_main_isolate(&raw const test));
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        rt::local!(thread, WorkerIsolateThread);
        WorkerIsolateThread::ctor(thread, c"worker".as_ptr(), &raw mut test);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_SharedStringInClientGlobalHandle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_SharedStringInClientGlobalHandle_Test_test_info_() {
    *SharedStringsTest_SharedStringInClientGlobalHandle_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f796);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedStringInClientGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    471,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                471,
            ),
            unique_ptr_f796::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SharedStringsTest_SharedStringInClientGlobalHandle_Test>>(
                    TestFactoryImpl::<SharedStringsTest_SharedStringInClientGlobalHandle_Test>::internal_new_ae41d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_SharedStringInClientGlobalHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForPagePromotions {
    pub base: Thread,
    pub test_: *mut MultiClientIsolateTest,
    pub shared_string_: *mut Handle<String_>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForPagePromotions_vtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub delete: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub Run: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub Dispatch: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
}

impl rt::Destroy for ClientIsolateThreadForPagePromotions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForPagePromotions) {
        ClientIsolateThreadForPagePromotions::dtor(this)
    }
}

pub static ClientIsolateThreadForPagePromotions_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForPagePromotions_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForPagePromotions_vtable {
        destroy: ClientIsolateThreadForPagePromotions::dtor,
        delete: |p0| unsafe {
            ClientIsolateThreadForPagePromotions::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ClientIsolateThreadForPagePromotions::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ClientIsolateThreadForPagePromotions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        shared_string: *mut Handle<String_>,
        witness: *const ManualGCScope,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr = &raw const ClientIsolateThreadForPagePromotions_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
        (*this).shared_string_ = shared_string;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::check!((*v8_flags.p()).minor_ms.to_bool(), V8_Fatal, c"v8_flags.minor_ms");
        let client = MultiClientIsolateTest::NewClientIsolate((*this).test_);
        let i_client = client as *mut crate::src::execution::isolate::Isolate;
        let factory = crate::src::execution::isolate::Isolate::factory(i_client);
        let heap = crate::src::execution::isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let young_object = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    factory as *mut FactoryBase<Factory>,
                    1,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(young_object.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address = HeapObject::address(
                young_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            );
            let mut handles = vector_Handle_FixedArray::new();
            let _handles = rt::guard(&raw mut handles);
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            HeapInternalsBase::FillCurrentPage(this as *mut HeapInternalsBase, Heap::new_space(heap), &raw mut handles);
            rt::check!(
                !Heap::Contains(heap, (*(*this).shared_string_).internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!heap->Contains(**shared_string_)"
            );
            rt::check!(
                Heap::SharedHeapContains(heap, (*(*this).shared_string_).internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"heap->SharedHeapContains(**shared_string_)"
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                young_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(
                    (*(*this).shared_string_).internal_op_deref_const_a21ff().base.base,
                ),
                kDefaultMode,
            );
            InvokeMajorGC(i_client);
            Heap::CompleteSweepingFull(heap, complete_sweeping_reason::kTesting);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(young_object.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            rt::check!(
                Heap::Contains(heap, young_object.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"heap->Contains(*young_object)"
            );
            let _cmp = CmpEQImpl_usize_usize(
                young_object_address,
                HeapObject::address(
                    young_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"young_object_address == young_object->address()");
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                young_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
            );
            rt::check!(RememberedSet::<3>::Contains(MutablePage::FromHeapObject(i_client, young_object.internal_op_deref_const_6bcd5().base), slot.base.address()), V8_Fatal, c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        Isolate::Dispose(client);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate((*this).test_),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    MultiClientIsolateTest::i_main_isolate((*this).test_),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3ba5c.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_vtable {
        destroy: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if !(*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        rt::local!(no_stress_concurrent_allocation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_stress_concurrent_allocation,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let _no_stress_concurrent_allocation = rt::guard(no_stress_concurrent_allocation); // For SealCurrentObjects.
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<crate::src::execution::isolate::Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = crate::src::execution::isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = crate::src::execution::isolate::Isolate::heap(shared_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_TestBody_raw_one_byte.p() as *const i8,
            allocation_type::kSharedOld,
        );
        rt::check!(
            Heap::Contains(shared_heap, shared_string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"shared_heap->Contains(*shared_string)"
        );
        rt::local!(thread, ClientIsolateThreadForPagePromotions);
        ClientIsolateThreadForPagePromotions::ctor(
            thread,
            c"worker".as_ptr(),
            &raw mut test,
            &raw mut shared_string,
            manual_gc_scope,
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_test_info_() {
    *SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f83);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterOldToSharedForPromotedPageFromClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_0f83::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test,
                >::internal_new_cbc5b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClient_Test_TestBody_raw_one_byte: rt::Const<
    [i8; 4],
> = rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_vtable {
    pub destroy:
        unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test),
    pub delete:
        unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test),
    pub SetUp:
        unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test),
    pub TearDown:
        unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test),
    pub TestBody:
        unsafe fn(*mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_VTABLE:
    rt::Const<(
        rt::VTable<SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_vtable {
        destroy: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) = &raw const SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if !(*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        rt::local!(no_stress_concurrent_allocation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_stress_concurrent_allocation,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let _no_stress_concurrent_allocation = rt::guard(no_stress_concurrent_allocation); // For SealCurrentObjects.
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<crate::src::execution::isolate::Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        // Prevent the incremental GC from finishing and finalizing in a
        // task.
        rt::local!(no_incremental_marking_task, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_incremental_marking_task,
            &raw mut (*v8_flags.p()).incremental_marking_task,
            false,
        );
        let _no_incremental_marking_task = rt::guard(no_incremental_marking_task);
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = crate::src::execution::isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = crate::src::execution::isolate::Isolate::heap(shared_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>, SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_TestBody_raw_one_byte.p() as *const i8, allocation_type::kSharedOld);
        rt::check!(
            Heap::Contains(shared_heap, shared_string.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"shared_heap->Contains(*shared_string)"
        );
        // Start an incremental shared GC such that shared_string resides on an
        // evacuation candidate.
        ForceEvacuationCandidate(NormalPage::FromHeapObject(shared_string.internal_op_deref_const_a21ff().base));
        let marking = Heap::incremental_marking(shared_heap);
        rt::check!(IncrementalMarking::IsStopped(marking), V8_Fatal, c"marking->IsStopped()");
        {
            rt::local!(safepoint_scope, SafepointScope);
            SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
                safepoint_scope,
                shared_isolate,
                kGlobalSafepointForSharedSpaceIsolate,
            );
            let _safepoint_scope = rt::guard(safepoint_scope);
            GCTracer::StartCycle(
                Heap::tracer(shared_heap),
                garbage_collector::MARK_COMPACTOR,
                garbage_collection_reason::kTesting,
                c"collector cctest".as_ptr(),
                gc_tracer_marking_type::kIncremental,
            );
            IncrementalMarking::Start(
                marking,
                garbage_collector::MARK_COMPACTOR,
                garbage_collection_reason::kTesting,
                c"testing".as_ptr(),
            );
        }
        rt::local!(thread, ClientIsolateThreadForPagePromotions);
        ClientIsolateThreadForPagePromotions::ctor(
            thread,
            c"worker".as_ptr(),
            &raw mut test,
            &raw mut shared_string,
            manual_gc_scope,
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_test_info_()
 {
    *SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_105a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    599,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                599,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                599,
            ),
            unique_ptr_105a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test,
                    >,
                >(TestFactoryImpl::<
                    SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test,
                >::internal_new_3c16c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

pub static SharedStringsTest_RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking_Test_TestBody_raw_one_byte: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForRetainingByRememberedSet {
    pub base: Thread,
    pub test_: *mut MultiClientIsolateTest,
    pub weak_ref_: *mut Persistent<crate::include::v8_primitive::String_>,
    pub client_isolate_: *mut Isolate,
    pub wakeup_counter_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForRetainingByRememberedSet_vtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub delete: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub Run: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub Dispatch: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
}

impl rt::Destroy for ClientIsolateThreadForRetainingByRememberedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForRetainingByRememberedSet) {
        ClientIsolateThreadForRetainingByRememberedSet::dtor(this)
    }
}

pub static ClientIsolateThreadForRetainingByRememberedSet_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForRetainingByRememberedSet_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForRetainingByRememberedSet_vtable {
        destroy: ClientIsolateThreadForRetainingByRememberedSet::dtor,
        delete: |p0| unsafe {
            ClientIsolateThreadForRetainingByRememberedSet::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ClientIsolateThreadForRetainingByRememberedSet::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ClientIsolateThreadForRetainingByRememberedSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        weak_ref: *mut Persistent<crate::include::v8_primitive::String_>,
        witness: *const ManualGCScope,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr =
            &raw const ClientIsolateThreadForRetainingByRememberedSet_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
        (*this).weak_ref_ = weak_ref;
        (*this).wakeup_counter_ = 0;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::check!((*v8_flags.p()).minor_ms.to_bool(), V8_Fatal, c"v8_flags.minor_ms");
        (*this).client_isolate_ = MultiClientIsolateTest::NewClientIsolate((*this).test_);
        let i_client = (*this).client_isolate_ as *mut crate::src::execution::isolate::Isolate;
        let factory = crate::src::execution::isolate::Isolate::factory(i_client);
        let heap = crate::src::execution::isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).client_isolate_));
            let _scope = rt::scoped(HandleScope::new(i_client));
            let young_object = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                1,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(young_object.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address =
                HeapObject::address(young_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let mut handles = vector_Handle_FixedArray::new();
            let _handles = rt::guard(&raw mut handles);
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            HeapInternalsBase::FillCurrentPage(this as *mut HeapInternalsBase, Heap::new_space(heap), &raw mut handles);
            // Create a new to shared reference.
            rt::check!(!(*(*this).weak_ref_).base.base.IsEmpty(), V8_Fatal, c"!weak_ref_->IsEmpty()");
            let shared_string =
                Utils::OpenHandle_String__String_(PersistentBase::<crate::include::v8_primitive::String_>::Get(
                    (*this).weak_ref_ as *const PersistentBase<crate::include::v8_primitive::String_>,
                    (*this).client_isolate_,
                ));
            rt::check!(
                !Heap::Contains(heap, shared_string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!heap->Contains(*shared_string)"
            );
            rt::check!(
                Heap::SharedHeapContains(heap, shared_string.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"heap->SharedHeapContains(*shared_string)"
            );
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                young_object.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                Tagged_Object::new_TaggedImpl_1_usize(shared_string.internal_op_deref_const_a21ff().base.base),
                kDefaultMode,
            );
            InvokeMajorGC(i_client);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(young_object.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            rt::check!(
                Heap::Contains(heap, young_object.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"heap->Contains(*young_object)"
            );
            let _cmp = CmpEQImpl_usize_usize(
                young_object_address,
                HeapObject::address(young_object.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            );
            rt::check!(_cmp, V8_Fatal, c"young_object_address == young_object->address()");
            // GC should still be in progress (unless heap verification is enabled).
            rt::check!(
                FlagValues::verify_heap.to_bool() || Heap::sweeping_in_progress(heap),
                V8_Fatal,
                c"!v8_flags.verify_heap implies heap->sweeping_in_progress()"
            );
            // Inform main thread that the client is set up and is doing a GC.
            TaskRunner::PostTask(
                rt::scoped(Platform::GetForegroundTaskRunner(
                    V8::GetCurrentPlatform(),
                    MultiClientIsolateTest::main_isolate((*this).test_),
                ))
                .0
                .op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                    &mut rt::scoped(make_unique_WakeupTask_0(
                        MultiClientIsolateTest::i_main_isolate((*this).test_),
                        MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cc196.p() }),
            );
            // We need to ensure that the shared GC does not scan the stack for this
            // client, otherwise some objects may survive.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            // Wait for main thread to do a shared GC.
            while (*this).wakeup_counter_ < 1 {
                PumpMessageLoop(V8::GetCurrentPlatform(), Self::isolate(this), message_loop_behavior::kWaitForWork);
            }
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                young_object.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            );
            rt::check!(RememberedSet::<3>::Contains(MutablePage::FromHeapObject(i_client, young_object.internal_op_deref_const_a21ff().base), slot.base.address()), V8_Fatal, c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        Isolate::Dispose((*this).client_isolate_);
        // Inform main thread that client is finished.
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate((*this).test_),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    MultiClientIsolateTest::i_main_isolate((*this).test_),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e045a.p() }),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).client_isolate_ }

    #[inline]
    pub unsafe fn wakeup_counter(this: *mut Self) -> *mut i32 { &raw mut (*this).wakeup_counter_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_vtable {
        destroy: SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if !(*v8_flags.p()).minor_ms.to_bool() {
            return;
        }
        rt::local!(no_stress_concurrent_allocation, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_stress_concurrent_allocation,
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            false,
        );
        let _no_stress_concurrent_allocation = rt::guard(no_stress_concurrent_allocation); // For SealCurrentObjects.
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<crate::src::execution::isolate::Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let isolate = MultiClientIsolateTest::main_isolate(&raw const test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = crate::src::execution::isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = crate::src::execution::isolate::Isolate::heap(shared_isolate);
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, shared_heap);
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        // Create two weak references to Strings. One should die, the other should be
        // kept alive by the client isolate.
        let mut live_weak_ref = Persistent::<crate::include::v8_primitive::String_>::new();
        let _live_weak_ref = rt::guard(&raw mut live_weak_ref);
        let mut dead_weak_ref = Persistent::<crate::include::v8_primitive::String_>::new();
        let _dead_weak_ref = rt::guard(&raw mut dead_weak_ref);
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let live_shared_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_TestBody_raw_one_byte.p()
                        as *const i8,
                    allocation_type::kSharedOld,
                ),
            );
            rt::check!(
                Heap::Contains(shared_heap, live_shared_string.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"shared_heap->Contains(*live_shared_string)"
            );
            PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut live_weak_ref.base,
                isolate,
                &Utils::ToLocal_DirectHandle_String_(live_shared_string),
            );
            PersistentBase::<crate::include::v8_primitive::String_>::SetWeak(&raw mut live_weak_ref.base);
            let dead_shared_string = DirectHandle::<String_>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_TestBody_raw_one_byte.p()
                        as *const i8,
                    allocation_type::kSharedOld,
                ),
            );
            rt::check!(
                Heap::Contains(shared_heap, dead_shared_string.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"shared_heap->Contains(*dead_shared_string)"
            );
            PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut dead_weak_ref.base,
                isolate,
                &Utils::ToLocal_DirectHandle_String_(dead_shared_string),
            );
            PersistentBase::<crate::include::v8_primitive::String_>::SetWeak(&raw mut dead_weak_ref.base);
        }
        rt::local!(thread, ClientIsolateThreadForRetainingByRememberedSet);
        ClientIsolateThreadForRetainingByRememberedSet::ctor(
            thread,
            c"worker".as_ptr(),
            &raw mut test,
            &raw mut live_weak_ref,
            manual_gc_scope,
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        // Wait for client isolate to allocate objects and start a GC.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        // Do shared GC. The live weak ref should be kept alive via an OLD_TO_SHARED
        // slot in the client isolate.
        rt::check!(!live_weak_ref.base.base.IsEmpty(), V8_Fatal, c"!live_weak_ref.IsEmpty()");
        rt::check!(!dead_weak_ref.base.base.IsEmpty(), V8_Fatal, c"!dead_weak_ref.IsEmpty()");
        CollectSharedGarbage(crate::src::execution::isolate::Isolate::heap(i_isolate));
        rt::check!(!live_weak_ref.base.base.IsEmpty(), V8_Fatal, c"!live_weak_ref.IsEmpty()");
        rt::check!(dead_weak_ref.base.base.IsEmpty(), V8_Fatal, c"dead_weak_ref.IsEmpty()");
        // Inform client that shared GC is finished.
        let mut thread_wakeup_task = make_unique_WakeupTask_0(
            ClientIsolateThreadForRetainingByRememberedSet::isolate(thread)
                as *mut crate::src::execution::isolate::Isolate,
            ClientIsolateThreadForRetainingByRememberedSet::wakeup_counter(thread),
        );
        let _thread_wakeup_task = rt::guard(&raw mut thread_wakeup_task);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                ClientIsolateThreadForRetainingByRememberedSet::isolate(thread),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(&raw mut thread_wakeup_task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1cf3b.p() }),
        );
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 2 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_test_info_() {
    *SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8ce7_76073c4e62888ce7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedObjectRetainedByClientRememberedSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                761,
            ),
            __Cr_unique_ptr_8ce7_76073c4e62888ce7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test,
                >::internal_new_7f26b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

pub static SharedStringsTest_SharedObjectRetainedByClientRememberedSet_Test_TestBody_raw_one_byte: rt::Const<[i8; 4]> =
    rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress1424955ClientIsolateThread {
    pub base: Thread,
    pub test_: *mut MultiClientIsolateTest,
    pub client_isolate_: *mut Isolate,
    pub wakeup_counter_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress1424955ClientIsolateThread_vtable {
    pub destroy: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub delete: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub Run: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub Dispatch: unsafe fn(*mut Regress1424955ClientIsolateThread),
}

impl rt::Destroy for Regress1424955ClientIsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regress1424955ClientIsolateThread) { Regress1424955ClientIsolateThread::dtor(this) }
}

pub static Regress1424955ClientIsolateThread_VTABLE: rt::Const<
    (rt::VTable<Regress1424955ClientIsolateThread_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Regress1424955ClientIsolateThread_vtable {
        destroy: Regress1424955ClientIsolateThread::dtor,
        delete: |p0| unsafe {
            Regress1424955ClientIsolateThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Regress1424955ClientIsolateThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl Regress1424955ClientIsolateThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8, test: *mut MultiClientIsolateTest) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr = &raw const Regress1424955ClientIsolateThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
        (*this).wakeup_counter_ = 0;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        (*this).client_isolate_ = MultiClientIsolateTest::NewClientIsolate((*this).test_);
        let i_client = (*this).client_isolate_ as *mut crate::src::execution::isolate::Isolate;
        let i_client_heap = crate::src::execution::isolate::Isolate::heap(i_client);
        let factory = crate::src::execution::isolate::Isolate::factory(i_client);
        {
            // Allocate an object so that there is work for the sweeper. Otherwise,
            // starting a minor GC after a full GC may finalize sweeping since it is
            // out of work.
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).client_isolate_));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                factory as *mut FactoryBase<Factory>,
                64,
                allocation_type::kOld,
                AllocationHint::new(),
            );
            // Start sweeping.
            InvokeMajorGC(i_client);
            rt::check!(Heap::sweeping_in_progress(i_client_heap), V8_Fatal, c"i_client_heap->sweeping_in_progress()");
            // Inform the initiator thread it's time to request a global safepoint.
            TaskRunner::PostTask(
                rt::scoped(Platform::GetForegroundTaskRunner(
                    V8::GetCurrentPlatform(),
                    MultiClientIsolateTest::main_isolate((*this).test_),
                ))
                .0
                .op_arrow(),
                __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                    &mut rt::scoped(make_unique_WakeupTask_0(
                        MultiClientIsolateTest::i_main_isolate((*this).test_),
                        MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                    ))
                    .0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9bf2c.p() }),
            );
            // Wait for the initiator thread to request a global safepoint.
            while !GlobalSafepoint::IsRequestedForTesting(crate::src::execution::isolate::Isolate::global_safepoint(
                crate::src::execution::isolate::Isolate::shared_space_isolate(i_client),
            )) {
                OS::Sleep(TimeDelta::FromMilliseconds(1));
            }
            // Start a minor GC. This will cause this client isolate to join the
            // global safepoint. At which point, the initiator isolate will try to
            // finalize sweeping on behalf of this client isolate.
            InvokeMinorGC(i_client);
        }
        // Wait for the initiator isolate to finish the shared GC.
        while (*this).wakeup_counter_ < 1 {
            PumpMessageLoop(V8::GetCurrentPlatform(), (*this).client_isolate_, message_loop_behavior::kWaitForWork);
        }
        Isolate::Dispose((*this).client_isolate_);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate((*this).test_),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    MultiClientIsolateTest::i_main_isolate((*this).test_),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_271d2.p() }),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).client_isolate_ }

    #[inline]
    pub unsafe fn wakeup_counter(this: *mut Self) -> *mut i32 { &raw mut (*this).wakeup_counter_ }
}

/// TOOD(pthier): This test doesn't belong here. It should be moved to
/// shared-heap testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_Regress1424955_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_Regress1424955_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_Regress1424955_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_Regress1424955_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_Regress1424955_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_Regress1424955_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_Regress1424955_Test),
    pub Setup: unsafe fn(*mut SharedStringsTest_Regress1424955_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_Regress1424955_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_Regress1424955_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_Regress1424955_Test_vtable {
        destroy: SharedStringsTest_Regress1424955_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_Regress1424955_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_Regress1424955_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_Regress1424955_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_Regress1424955_Test_VTABLE.0.0.slots as *const rt::Table;
        // TOOD(pthier): This test doesn't belong here. It should be moved to
        // shared-heap testing.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        // When heap verification is enabled, sweeping is finalized in the atomic
        // pause. This issue requires that sweeping is still in progress after the
        // atomic pause is finished.
        if FlagValues::verify_heap.to_bool() {
            return;
        }
        rt::local!(shared_heap, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_heap, &raw mut (*v8_flags.p()).shared_heap, true);
        let _shared_heap = rt::guard(shared_heap);
        FlagList::EnforceFlagImplications();
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, std::ptr::null_mut::<crate::src::execution::isolate::Isolate>());
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        rt::local!(thread, Regress1424955ClientIsolateThread);
        Regress1424955ClientIsolateThread::ctor(thread, c"worker".as_ptr(), &raw mut test);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        // Wait for client thread to start sweeping.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        // Client isolate waits for this isolate to request a global safepoint and
        // then triggers a minor GC.
        CollectSharedGarbage(crate::src::execution::isolate::Isolate::heap(MultiClientIsolateTest::i_main_isolate(
            &raw const test,
        )));
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                Regress1424955ClientIsolateThread::isolate(thread),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    Regress1424955ClientIsolateThread::isolate(thread) as *mut crate::src::execution::isolate::Isolate,
                    Regress1424955ClientIsolateThread::wakeup_counter(thread),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ecef7.p() }),
        );
        // Wait for client isolate to finish the minor GC and dispose of its isolate.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 2 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_Regress1424955_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_Regress1424955_Test_test_info_() {
    *SharedStringsTest_Regress1424955_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b493);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress1424955".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    919,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                919,
            ),
            unique_ptr_b493::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SharedStringsTest_Regress1424955_Test>>(TestFactoryImpl::<
                        SharedStringsTest_Regress1424955_Test,
                    >::internal_new_c462a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_Regress1424955_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

/// This client isolate thread and the following test are equivalent to
/// `HeapTest.ConservativePinningScopeMarkCompactRetainsObjectReachableFromStack`
/// in heap-unittest.cc but for client isolates and shared heap GCs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForConservativePinningScope {
    pub base: Thread,
    pub test_: *mut MultiClientIsolateTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForConservativePinningScope_vtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub delete: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub Run: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub Dispatch: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
}

impl rt::Destroy for ClientIsolateThreadForConservativePinningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForConservativePinningScope) {
        ClientIsolateThreadForConservativePinningScope::dtor(this)
    }
}

pub static ClientIsolateThreadForConservativePinningScope_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForConservativePinningScope_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForConservativePinningScope_vtable {
        destroy: ClientIsolateThreadForConservativePinningScope::dtor,
        delete: |p0| unsafe {
            ClientIsolateThreadForConservativePinningScope::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ClientIsolateThreadForConservativePinningScope::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ClientIsolateThreadForConservativePinningScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        witness: *const ManualGCScope,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(name, 0));
        (*this).base.vptr =
            &raw const ClientIsolateThreadForConservativePinningScope_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let client = MultiClientIsolateTest::NewClientIsolate((*this).test_);
        let i_client = client as *mut crate::src::execution::isolate::Isolate;
        let shared_isolate = crate::src::execution::isolate::Isolate::shared_space_isolate(i_client);
        let shared_heap = crate::src::execution::isolate::Isolate::heap(shared_isolate);
        let factory = crate::src::execution::isolate::Isolate::factory(i_client);
        let heap = crate::src::execution::isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            rt::local!(conservative_pinning_scope, ConservativePinningScope);
            ConservativePinningScope::ctor(conservative_pinning_scope, heap);
            let _conservative_pinning_scope = rt::guard(conservative_pinning_scope);
            // The main isolate's conservative stack visitor will find this on the
            // client isolate's stack, so `object` will be retained and not move
            // during GC.
            // Use a `Global` to check whether `object` is actually retained. There
            // should be no other references to it.
            let mut global = Global::<crate::include::v8_primitive::String_>::new();
            let _global = rt::guard(&raw mut global);
            let object_address: usize = {
                let _nested_handle_scope = rt::scoped(HandleScope::new(i_client));
                let shared_string =
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        factory as *mut FactoryBase<Factory>,
                        ClientIsolateThreadForConservativePinningScope_Run_raw_one_byte.p() as *const i8,
                        allocation_type::kSharedOld,
                    );
                rt::check!(
                    Heap::Contains(shared_heap, shared_string.internal_op_deref_const_a21ff().base),
                    V8_Fatal,
                    c"shared_heap->Contains(*shared_string)"
                );
                // Set a weak Global reference to `str` to check that it isn't
                // reclaimed. Scavenger should not strongify weak Globals.
                PersistentBase::<crate::include::v8_primitive::String_>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut global.base,
                    client,
                    &Utils::ToLocal_Handle_String_(shared_string),
                );
                PersistentBase::<crate::include::v8_primitive::String_>::SetWeak(&raw mut global.base);
                HeapObject::address(shared_string.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            };
            rt::check!(!global.base.base.IsEmpty(), V8_Fatal, c"!global.IsEmpty()");
            rt::check!(
                PersistentBase::<crate::include::v8_primitive::String_>::IsWeak(&raw const global.base),
                V8_Fatal,
                c"global.IsWeak()"
            );
            Heap::CollectGarbageShared(
                crate::src::execution::isolate::Isolate::heap(i_client),
                crate::src::execution::isolate::Isolate::main_thread_local_heap(i_client),
                garbage_collection_reason::kTesting,
            );
            rt::check!(
                PersistentBase::<crate::include::v8_primitive::String_>::IsWeak(&raw const global.base),
                V8_Fatal,
                c"global.IsWeak()"
            );
            rt::check!(!global.base.base.IsEmpty(), V8_Fatal, c"!global.IsEmpty()");
            // Make sure `object_address` isn't optimized away.
            let _cmp = CmpEQImpl_usize_usize(
                HeapObject::address(
                    Utils::OpenDirectHandle_String__ptr(
                        Local::<crate::include::v8_primitive::String_>::op_deref(&PersistentBase::<
                            crate::include::v8_primitive::String_,
                        >::Get(
                            &raw const global.base, client
                        )),
                        false,
                    )
                    .internal_op_deref_const_6bcd5()
                    .op_arrow() as *const HeapObject,
                ),
                object_address,
            );
            rt::check!(_cmp, V8_Fatal, c"(*Utils::OpenDirectHandle(*global.Get(client)))->address() == object_address");
        }
        Isolate::Dispose(client);
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate((*this).test_),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_WakeupTask_e5cf(
                &mut rt::scoped(make_unique_WakeupTask_0(
                    MultiClientIsolateTest::i_main_isolate((*this).test_),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test_),
                ))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5d811.p() }),
        );
    }
}

pub static ClientIsolateThreadForConservativePinningScope_Run_raw_one_byte: rt::Const<[i8; 4]> =
    rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_ConservativePinningScopeInClientIsolate_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_ConservativePinningScopeInClientIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_vtable {
        destroy: SharedStringsTest_ConservativePinningScopeInClientIsolate_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_ConservativePinningScopeInClientIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_ConservativePinningScopeInClientIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_ConservativePinningScopeInClientIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // `v8_flags.conservative_stack_scanning` is constexpr in some builds.
        if (*v8_flags.p()).conservative_stack_scanning.to_bool() {
            return;
        }
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        rt::local!(no_scavenger_conservative_object_pinning, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_scavenger_conservative_object_pinning,
            &raw mut (*v8_flags.p()).scavenger_conservative_object_pinning,
            false,
        );
        let _no_scavenger_conservative_object_pinning = rt::guard(no_scavenger_conservative_object_pinning);
        rt::local!(no_precise_object_pinning, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_precise_object_pinning,
            &raw mut (*v8_flags.p()).precise_object_pinning,
            false,
        );
        let _no_precise_object_pinning = rt::guard(no_precise_object_pinning);
        rt::local!(no_scavenger_precise_object_pinning, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            no_scavenger_precise_object_pinning,
            &raw mut (*v8_flags.p()).scavenger_precise_object_pinning,
            false,
        );
        let _no_scavenger_precise_object_pinning = rt::guard(no_scavenger_precise_object_pinning);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, MultiClientIsolateTest::i_main_isolate(&raw const test));
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        rt::local!(thread, ClientIsolateThreadForConservativePinningScope);
        ClientIsolateThreadForConservativePinningScope::ctor(
            thread,
            c"worker".as_ptr(),
            &raw mut test,
            manual_gc_scope,
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            PumpMessageLoop(
                V8::GetCurrentPlatform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                message_loop_behavior::kWaitForWork,
            );
        }
        Thread::Join(thread as *mut Thread);
    }
}

pub static SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_test_info_() {
    *SharedStringsTest_ConservativePinningScopeInClientIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1134_31134);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativePinningScopeInClientIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1029,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1029,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1029,
            ),
            __Cr_unique_ptr_1134_31134::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_ConservativePinningScopeInClientIsolate_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_ConservativePinningScopeInClientIsolate_Test,
                >::internal_new_7ac7c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_ConservativePinningScopeInClientIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_InternalizeWithoutSharedStringTable_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_InternalizeWithoutSharedStringTable_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_InternalizeWithoutSharedStringTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_InternalizeWithoutSharedStringTable_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_InternalizeWithoutSharedStringTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_InternalizeWithoutSharedStringTable_Test_vtable {
        destroy: SharedStringsTest_InternalizeWithoutSharedStringTable_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_InternalizeWithoutSharedStringTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_InternalizeWithoutSharedStringTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_InternalizeWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_InternalizeWithoutSharedStringTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = crate::src::execution::isolate::Isolate::factory(main_isolate);
        let _handle_scope = rt::scoped(HandleScope::new(main_isolate));
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = base_Vector_d161b::<u16>::new_T_usize(&raw mut raw_two_byte as *const u16, 3);
        // Old generation 1- and 2-byte seq strings are in-place internalizable, but
        // not shared without shared string table.
        let old_one_byte_seq = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                main_factory as *mut FactoryBase<Factory>,
                SharedStringsTest_InternalizeWithoutSharedStringTable_Test_TestBody_raw_one_byte.p() as *const i8,
                allocation_type::kOld,
            ),
        );
        rt::check!(
            !String_::IsShared(old_one_byte_seq.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!old_one_byte_seq->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(old_one_byte_seq.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*old_one_byte_seq)"
        );
        let old_two_byte_seq = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewStringFromTwoByte(main_factory, two_byte, allocation_type::kOld).ToHandleChecked(),
        );
        rt::check!(
            !String_::IsShared(old_two_byte_seq.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!old_two_byte_seq->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(old_two_byte_seq.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*old_two_byte_seq)"
        );
        // Internalized strings are not shared without shared string table.
        let seed = HashSeed::new_Isolate_ptr(main_isolate);
        let one_byte_intern = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_NewOneByteInternalizedString_Vector_const_u8_u32_acd29(
                main_factory as *mut FactoryBase<Factory>,
                OneByteVector(
                    SharedStringsTest_InternalizeWithoutSharedStringTable_Test_TestBody_raw_one_byte.p() as *const i8
                ),
                StringHasher::HashSequentialString_i8(
                    SharedStringsTest_InternalizeWithoutSharedStringTable_Test_TestBody_raw_one_byte.p() as *const i8,
                    3,
                    seed,
                    std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
                ),
            ),
        );
        rt::check!(
            !String_::IsShared(one_byte_intern.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!one_byte_intern->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(one_byte_intern.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*one_byte_intern)"
        );
        let two_byte_intern = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_NewTwoByteInternalizedString_Vector_const_u16_u32_2d810(
                main_factory as *mut FactoryBase<Factory>,
                two_byte,
                StringHasher::HashSequentialString_u16(
                    &raw mut raw_two_byte as *const u16,
                    3,
                    seed,
                    std::ptr::null_mut::<__Cr_optional_15d95<bool>>(),
                ),
            ),
        );
        rt::check!(
            !String_::IsShared(two_byte_intern.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!two_byte_intern->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(two_byte_intern.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*two_byte_intern)"
        );
    }
}

pub static SharedStringsTest_InternalizeWithoutSharedStringTable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_InternalizeWithoutSharedStringTable_Test_test_info_() {
    *SharedStringsTest_InternalizeWithoutSharedStringTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9dcf_69dcf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1059,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1059,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1059,
            ),
            __Cr_unique_ptr_9dcf_69dcf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_InternalizeWithoutSharedStringTable_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_InternalizeWithoutSharedStringTable_Test,
                >::internal_new_19db3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_InternalizeWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

pub static SharedStringsTest_InternalizeWithoutSharedStringTable_Test_TestBody_raw_one_byte: rt::Const<[i8; 4]> =
    rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_vtable {
        destroy: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let mut isolate_wrapper = IsolateParkOnDisposeWrapper::new(
            MultiClientIsolateTest::NewClientIsolate(&raw mut test),
            MultiClientIsolateTest::main_isolate(&raw const test),
        );
        let _isolate_wrapper = rt::guard(&raw mut isolate_wrapper);
        let mut main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let mut main_factory = crate::src::execution::isolate::Isolate::factory(main_isolate);
        let client_isolate = isolate_wrapper.isolate as *mut crate::src::execution::isolate::Isolate;
        let client_factory = crate::src::execution::isolate::Isolate::factory(client_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        let _client_scope = rt::scoped(HandleScope::new(client_isolate));
        let mut shared_string = DirectHandle::<String_>::new();
        let mut main_internalized = DirectHandle::<String_>::new();
        // Park the client isolate while we do work on the main isolate. Otherwise we
        // could get a deadlock when a global safepoint is requested.
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_95456(
            crate::src::execution::isolate::Isolate::main_thread_local_isolate(client_isolate),
            SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda {
                shared_string: &raw mut shared_string,
                main_isolate: &raw mut main_isolate,
                main_factory: &raw mut main_factory,
                main_internalized: &raw mut main_internalized,
            },
        );
        // Internalize shared string on client isolate.
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate_wrapper.isolate));
            let client_internalized =
                Factory::InternalizeString_String__DirectHandle_String_(client_factory, shared_string);
            // Internalized string is not shared.
            rt::check!(
                !String_::IsShared(client_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!client_internalized->IsShared()"
            );
            rt::check!(
                !HeapLayout::InAnySharedSpace(client_internalized.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"!HeapLayout::InAnySharedSpace(*client_internalized)"
            );
            // Shared string is still shared.
            rt::check!(
                String_::IsShared(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"shared_string->IsShared()"
            );
            rt::check!(
                HeapLayout::InAnySharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"HeapLayout::InAnySharedSpace(*shared_string)"
            );
            // Both have the same, valid hash.
            rt::check!(
                Name::IsHashFieldComputed(Name::raw_hash_field(
                    shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
                )),
                V8_Fatal,
                c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
            );
            rt::check!(
                Name::IsHashFieldComputed(Name::raw_hash_field(
                    client_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
                )),
                V8_Fatal,
                c"String::IsHashFieldComputed(client_internalized->raw_hash_field())"
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                Name::hash(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
                Name::hash(client_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            );
            rt::check!(_cmp, V8_Fatal, c"shared_string->hash() == client_internalized->hash()");
            // Internalized strings on client and main isolate are not the same object.
            rt::check!(
                !client_internalized.equals(main_internalized),
                V8_Fatal,
                c"!client_internalized.equals(main_internalized)"
            );
            let _cmp = CmpNEImpl_3cd4(
                client_internalized.internal_op_deref_const_6bcd5(),
                main_internalized.internal_op_deref_const_6bcd5(),
            );
            rt::check!(_cmp, V8_Fatal, c"*client_internalized != *main_internalized");
            // Internalized strings on client and main isolate are not comparable.
            rt::check!(
                !String_::Equals(
                    client_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    main_internalized.internal_op_deref_const_6bcd5()
                ),
                V8_Fatal,
                c"!client_internalized->Equals(*main_internalized)"
            );
        }
    }
}

pub static SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_test_info_() {
    *SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InternalizeSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1104,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1104,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1104,
            ),
            unique_ptr_b7c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test,
                >::internal_new_b27b2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda {
    pub shared_string: *mut DirectHandle<String_>,
    pub main_isolate: *mut *mut crate::src::execution::isolate::Isolate,
    pub main_factory: *mut *mut Factory,
    /// Internalize shared string on the main isolate.
    pub main_internalized: *mut DirectHandle<String_>,
}

impl SharedStringsTest_InternalizeSharedWithoutSharedStringTable_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Create a new shared string on the main isolate.
        let kStringLength: i32 = 14;
        let kInternalize = false;
        *(*this).shared_string =
            CreateSharedOneByteString(*(*this).main_isolate, *(*this).main_factory, kStringLength, kInternalize).first;
        rt::check!(
            String_::IsShared((*(*this).shared_string).op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared_string->IsShared()"
        );
        rt::check!(
            HeapLayout::InAnySharedSpace((*(*this).shared_string).internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Internalize shared string on the main isolate.
        *(*this).main_internalized =
            Factory::InternalizeString_String__DirectHandle_String_(*(*this).main_factory, *(*this).shared_string);
        // Internalized string is not shared.
        rt::check!(
            !String_::IsShared((*(*this).main_internalized).op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!main_internalized->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace((*(*this).main_internalized).internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        // Shared string is still shared.
        rt::check!(
            String_::IsShared((*(*this).shared_string).op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared_string->IsShared()"
        );
        rt::check!(
            HeapLayout::InAnySharedSpace((*(*this).shared_string).internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        CheckSharedStringIsEqualCopy(*(*this).shared_string, *(*this).main_internalized);
        // Both have the same, valid hash.
        rt::check!(
            Name::IsHashFieldComputed(Name::raw_hash_field(
                (*(*this).shared_string).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            )),
            V8_Fatal,
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        rt::check!(
            Name::IsHashFieldComputed(Name::raw_hash_field(
                (*(*this).main_internalized).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            )),
            V8_Fatal,
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Name::hash((*(*this).shared_string).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            Name::hash(
                (*(*this).main_internalized).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"shared_string->hash() == main_internalized->hash()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_LookupSharedWithoutSharedStringTable_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_LookupSharedWithoutSharedStringTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_vtable {
        destroy: SharedStringsTest_LookupSharedWithoutSharedStringTable_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_LookupSharedWithoutSharedStringTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_LookupSharedWithoutSharedStringTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_LookupSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = crate::src::execution::isolate::Isolate::factory(main_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new string on the main isolate and internalize it.
        let kStringLength: i32 = 14;
        let kInternalize = true;
        let pair_158c { first: shared_string, second: maybe_internalized_string } =
            CreateSharedOneByteString(main_isolate, main_factory, kStringLength, kInternalize);
        let main_pre_internalized = maybe_internalized_string.ToHandleChecked();
        rt::check!(
            String_::IsShared(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared_string->IsShared()"
        );
        rt::check!(
            HeapLayout::InAnySharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        rt::check!(
            !String_::IsShared(main_pre_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!main_pre_internalized->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(main_pre_internalized.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*main_pre_internalized)"
        );
        // Internalize shared string on the main isolate.
        let main_internalized = Factory::InternalizeString_String__DirectHandle_String_(main_factory, shared_string);
        // Internalized string is not shared and equal to |main_pre_internalized|
        rt::check!(
            !String_::IsShared(main_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!main_internalized->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(main_internalized.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_74a09::<String_, String_>(
            main_internalized.internal_op_deref_const_6bcd5(),
            main_pre_internalized.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*main_internalized == *main_pre_internalized");
        // Shared string is still a sequential one-byte string.
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            Map::instance_type(
                HeapObject::map(
                    shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                )
                .op_arrow(),
            ),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"shared_string->map()->instance_type() == InstanceType::SHARED_SEQ_ONE_BYTE_STRING_TYPE"
        );
        // Shared string is still shared.
        rt::check!(
            String_::IsShared(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared_string->IsShared()"
        );
        rt::check!(
            HeapLayout::InAnySharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        CheckSharedStringIsEqualCopy(shared_string, main_internalized);
        // All strings have the same, valid hash.
        rt::check!(
            Name::IsHashFieldComputed(Name::raw_hash_field(
                shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            )),
            V8_Fatal,
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        rt::check!(
            Name::IsHashFieldComputed(Name::raw_hash_field(
                main_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            )),
            V8_Fatal,
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        rt::check!(
            Name::IsHashFieldComputed(Name::raw_hash_field(
                main_pre_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name
            )),
            V8_Fatal,
            c"String::IsHashFieldComputed(main_pre_internalized->raw_hash_field())"
        );
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Name::hash(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            Name::hash(main_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
        );
        rt::check!(_cmp, V8_Fatal, c"shared_string->hash() == main_internalized->hash()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            Name::hash(main_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
            Name::hash(main_pre_internalized.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name),
        );
        rt::check!(_cmp, V8_Fatal, c"main_internalized->hash() == main_pre_internalized->hash()");
    }
}

pub static SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_test_info_() {
    *SharedStringsTest_LookupSharedWithoutSharedStringTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a90);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LookupSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1175,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1175,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1175,
            ),
            unique_ptr_2a90::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_LookupSharedWithoutSharedStringTable_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_LookupSharedWithoutSharedStringTable_Test,
                >::internal_new_cac62());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_LookupSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test {
    pub base: SharedStringsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_vtable {
    pub destroy: unsafe fn(*mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test),
    pub delete: unsafe fn(*mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test),
    pub SetUp: unsafe fn(*mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test),
    pub TearDown: unsafe fn(*mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test),
    pub TestBody: unsafe fn(*mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test),
    pub Setup: unsafe fn(
        *mut SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_vtable {
        destroy: SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test::dtor,
        delete: |p0| unsafe {
            SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedStringsTest::ctor(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        rt::local!(shared_strings, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(shared_strings, &raw mut (*v8_flags.p()).shared_strings, true);
        let _shared_strings = rt::guard(shared_strings);
        FlagList::EnforceFlagImplications();
        let mut test = MultiClientIsolateTest::new();
        let _test = rt::guard(&raw mut test);
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = crate::src::execution::isolate::Isolate::factory(main_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new shared string on the main isolate.
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                main_factory as *mut FactoryBase<Factory>,
                SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_TestBody_raw_one_byte.p() as *const i8,
                allocation_type::kOld,
            ),
        );
        let shared_string = String_::Share_String__DirectHandle(main_isolate, string);
        rt::check!(
            !String_::IsShared(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!string->IsShared()"
        );
        rt::check!(
            !HeapLayout::InAnySharedSpace(string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InAnySharedSpace(*string)"
        );
        rt::check!(
            String_::IsShared(shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"shared_string->IsShared()"
        );
        rt::check!(
            HeapLayout::InAnySharedSpace(shared_string.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Original string can be externalized.
        rt::check!(
            String_::SupportsExternalization(
                string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
            ),
            V8_Fatal,
            c"string->SupportsExternalization(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        // Shared string can't be externalized.
        rt::check!(
            !String_::SupportsExternalization(
                shared_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                crate::include::v8_primitive::String_::ONE_BYTE_ENCODING
            ),
            V8_Fatal,
            c"!shared_string->SupportsExternalization( v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
    }
}

pub static SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_test_info_() {
    *SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ff3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalizeSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1222,
                );
                t_2.live()
            },
            GetTypeId_SharedStringsTest(),
            SuiteApiResolver::<SharedStringsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1222,
            ),
            SuiteApiResolver::<SharedStringsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1222,
            ),
            unique_ptr_9ff3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test>,
                >(TestFactoryImpl::<
                    SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test,
                >::internal_new_401b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SharedStringsTest::dtor(this as *mut SharedStringsTest); }
}

/// Create a new shared string on the main isolate.
pub static SharedStringsTest_ExternalizeSharedWithoutSharedStringTable_Test_TestBody_raw_one_byte: rt::Const<[i8; 17]> =
    rt::Const::new(rt::chars(b"foobarstringtest"));
