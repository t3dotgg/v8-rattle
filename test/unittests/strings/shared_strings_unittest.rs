// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/shared-strings-unittest.cc

use crate::instance_types;
use crate::include::v8_primitive;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, Persistent, PersistentBase};
use crate::include::v8_platform::{Platform, TaskRunner, TaskVtable};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
    StringEncoding,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrSharedStringsTestConservativePinningScopeInClientIsolateTest,
    UniquePtrSharedStringsTestExternalizeSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestInternalizeSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestInternalizeWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestLookupSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest,
    UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest,
    UniquePtrSharedStringsTestRegress1424955Test,
    UniquePtrSharedStringsTestSharedObjectRetainedByClientRememberedSetTest,
    UniquePtrSharedStringsTestSharedStringInClientGlobalHandleTest,
    UniquePtrSharedStringsTestSharedStringInGlobalHandleTest, UniquePtrSharedStringsTestStringShareTest, UniquePtrTask,
    UniquePtrU16ArrayU16, UniquePtrWakeupTask, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::utility::{PairStringDirectHandleString, make_pair};
use crate::lib::vector::{VectorFixedArrayHandleAllocator, VectorOneByteResource, VectorTwoByteResource};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_3, check_eq_2, check_eq_3, check_gt, check_implies, check_not_null, cmp_eq_impl,
    cmp_eq_impl_tagged_tagged_2, v8_fatal,
};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of_2};
use crate::src::base::vector::{ConstVector, Vector, one_byte_vector, vector_of_with_size};
use crate::src::common::globals::{AllocationHint, AllocationType, GarbageCollectionReason, GarbageCollector};
use crate::src::common::ptr_compr::MainCage;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::gc_tracer::{GCTracer, GCTracerMarkingType};
use crate::src::heap::heap::{
    CompleteSweepingReason, ConservativePinningScope, DisableConservativeStackScanningScopeForTesting, Heap,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, GlobalSafepoint, SafepointScope};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_cons_string, is_external_string_heap_object, is_internalized_string_heap_object,
    is_sliced_string_heap_object,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{String, StringShape};
use crate::src::objects::tagged::TaggedObject;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::utils::allocation::{delete_array_const, str_dup};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::make_unique_0_wakeup_task;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_111_VALUE, SOURCE_LOCATION_IMPL_117_VALUE, SOURCE_LOCATION_IMPL_198_VALUE,
    SOURCE_LOCATION_IMPL_225_VALUE, SOURCE_LOCATION_IMPL_375_VALUE, SOURCE_LOCATION_IMPL_483_VALUE,
    SOURCE_LOCATION_IMPL_529_VALUE, SOURCE_LOCATION_IMPL_579_VALUE, SOURCE_LOCATION_IMPL_609_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_shared_strings_test;
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope, force_evacuation_candidate,
    invoke_major_gc, invoke_minor_gc,
};
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub save_flags: SaveFlags,
}

impl SharedStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const SHARED_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const SHARED_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::destroy(&raw mut (*this).save_flags);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTest),
    pub delete: unsafe fn(*mut SharedStringsTest),
    pub set_up: unsafe fn(*mut SharedStringsTest),
    pub tear_down: unsafe fn(*mut SharedStringsTest),
    pub test_body: unsafe fn(*mut SharedStringsTest),
    pub setup: unsafe fn(*mut SharedStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_VTABLE: rt::Const<(rt::VTable<SharedStringsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedStringsTestVtable {
            destroy: SharedStringsTest::destroy,
            delete: |p0| unsafe {
                SharedStringsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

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

impl IsolateParkOnDisposeWrapper {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, isolate_to_park: *mut Isolate) -> Self {
        Self { isolate, isolate_to_park }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let main_isolate =
            isolate::Isolate::main_thread_local_isolate((*this).isolate_to_park as *mut isolate::Isolate);
        LocalIsolate::execute_main_thread_while_parked::<IsolateParkOnDisposeWrapperClosure>(
            main_isolate,
            IsolateParkOnDisposeWrapperClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateParkOnDisposeWrapperClosure {
    pub this_: *mut IsolateParkOnDisposeWrapper,
}

impl IsolateParkOnDisposeWrapperClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Isolate::dispose((*(*this).this_).isolate); }
}

impl rt::Destroy for IsolateParkOnDisposeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateParkOnDisposeWrapper) { IsolateParkOnDisposeWrapper::destroy(this) }
}

impl Call_2 for IsolateParkOnDisposeWrapperClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { IsolateParkOnDisposeWrapperClosure::call(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiClientIsolateTest {
    pub main_isolate: *mut Isolate,
    pub main_isolate_wakeup_counter: i32,
}

impl MultiClientIsolateTest {
    #[inline]
    pub unsafe fn new() -> Self {
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        let this = Self { main_isolate: Isolate::make(create_params), main_isolate_wakeup_counter: 0 };
        isolate::Isolate::enter(Self::i_main_isolate(&raw const this));
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        isolate::Isolate::exit(Self::i_main_isolate(this));
        Isolate::dispose((*this).main_isolate);
    }

    #[inline]
    pub unsafe fn main_isolate(this: *const Self) -> *mut Isolate { (*this).main_isolate }

    #[inline]
    pub unsafe fn i_main_isolate(this: *const Self) -> *mut isolate::Isolate {
        (*this).main_isolate as *mut isolate::Isolate
    }

    #[inline]
    pub unsafe fn main_isolate_wakeup_counter(this: *mut Self) -> *mut i32 {
        &raw mut (*this).main_isolate_wakeup_counter
    }

    #[inline]
    pub unsafe fn new_client_isolate(this: *mut Self) -> *mut Isolate {
        check_not_null!((*this).main_isolate, c"(main_isolate_) != nullptr");
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        Isolate::make(create_params)
    }
}

impl rt::Destroy for MultiClientIsolateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiClientIsolateTest) { MultiClientIsolateTest::destroy(this) }
}

pub unsafe fn collect_shared_garbage(heap: *mut Heap) {
    Heap::collect_garbage_shared(heap, Heap::main_thread_local_heap(heap), GarbageCollectionReason::Testing);
}

pub unsafe fn create_shared_one_byte_string(
    isolate: *mut isolate::Isolate,
    factory: *mut Factory,
    length: i32,
    internalize: bool,
) -> PairStringDirectHandleString {
    let ascii = rt::operator_new(rt::array_size::<i8>(length.wrapping_add(1) as usize, 0)) as *mut i8;
    // Don't make single character strings, which will end up deduplicating to
    // an RO string and mess up the string table hit test.
    check_gt!(length, 1, c"length > 1");
    for j in 0..length {
        *ascii.offset(j as isize) = b'a' as i8;
    }
    *ascii.offset(length as isize) = 0;
    let mut internalized = MaybeHandle::<String>::new();
    if internalize {
        // When testing concurrent string table hits, pre-internalize a string
        // of the same contents so all subsequent internalizations are hits.
        internalized = MaybeHandle::<String>::from_handle::<String>(Factory::internalize_string_string(
            factory,
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                ascii,
                AllocationType::Young,
            ),
        ));
        check!(
            is_internalized_string_heap_object(internalized.to_handle_checked().deref().base),
            c"IsInternalizedString(*internalized.ToHandleChecked())"
        );
    }
    let string = String::share_handle(
        isolate,
        FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            ascii,
            AllocationType::Old,
        ),
    );
    if !ascii.is_null() {
        rt::operator_delete(ascii as *mut rt::c_void);
    }
    check!(String::is_shared(string.arrow().arrow()), c"string->IsShared()");
    Name::ensure_hash(string.arrow().arrow() as *mut Name);
    PairStringDirectHandleString::from_pair_move_6::<Handle<String>, MaybeHandle<String>, String>(make_pair::<
        Handle<String>,
        MaybeHandle<String>,
    >(
        string,
        internalized,
    ))
}

pub unsafe fn check_shared_string_is_equal_copy(shared: DirectHandle<String>, original: DirectHandle<String>) {
    check!(String::is_shared(shared.arrow().arrow().arrow()), c"shared->IsShared()");
    check!(String::equals(shared.arrow().arrow().arrow(), original.deref()), c"shared->Equals(*original)");
    let _cmp = cmp_ne_impl_string(shared.deref(), original.deref());
    rt::check!(_cmp, v8_fatal, c"*shared != *original");
}

pub unsafe fn share_and_verify(isolate: *mut isolate::Isolate, string: Handle<String>) -> Handle<String> {
    let shared = String::share_handle(isolate, string);
    check!(String::is_shared(shared.arrow().arrow()), c"shared->IsShared()");
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
}

impl OneByteResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length };
        this.base.base.vptr = &raw const ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        check!(!Self::is_disposed(this), c"!IsDisposed()");
        delete_array_const::<i8>((*this).data);
        (*this).data = std::ptr::null::<i8>();
    }

    #[inline]
    pub unsafe fn is_disposed(this: *const Self) -> bool { (*this).data.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResourceVtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub is_cacheable: unsafe fn(*const OneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteResource),
    pub lock: unsafe fn(*const OneByteResource),
    pub unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResourceVtable {
        destroy: OneByteResource::destroy,
        delete: |p0| unsafe {
            OneByteResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: OneByteResource::dispose,
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteResource {
    pub base: ExternalStringResource,
    pub data: *const u16,
    pub length: usize,
}

impl TwoByteResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResource::destroy(this as *mut ExternalStringResource); }

    #[inline]
    pub unsafe fn new(data: *const u16, length: usize) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length };
        this.base.base.vptr = &raw const TWO_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        delete_array_const::<u16>((*this).data);
        (*this).data = std::ptr::null::<u16>();
    }

    #[inline]
    pub unsafe fn is_disposed(this: *const Self) -> bool { (*this).data.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteResourceVtable {
    pub destroy: unsafe fn(*mut TwoByteResource),
    pub delete: unsafe fn(*mut TwoByteResource),
    pub is_cacheable: unsafe fn(*const TwoByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TwoByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TwoByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TwoByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TwoByteResource),
    pub lock: unsafe fn(*const TwoByteResource),
    pub unlock: unsafe fn(*const TwoByteResource),
    pub data: unsafe fn(*const TwoByteResource) -> *const u16,
    pub length: unsafe fn(*const TwoByteResource) -> usize,
}

pub static TWO_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TwoByteResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TwoByteResourceVtable {
        destroy: TwoByteResource::destroy,
        delete: |p0| unsafe {
            TwoByteResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: TwoByteResource::dispose,
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: TwoByteResource::data,
        length: TwoByteResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalResourceFactory {
    pub one_byte_resources: VectorOneByteResource,
    pub two_byte_resources: VectorTwoByteResource,
}

impl ExternalResourceFactory {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { one_byte_resources: VectorOneByteResource::new(), two_byte_resources: VectorTwoByteResource::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        for res in rt::values(
            VectorOneByteResource::begin(&raw mut (*this).one_byte_resources).__i,
            VectorOneByteResource::end(&raw mut (*this).one_byte_resources).__i,
        ) {
            check!(OneByteResource::is_disposed(res), c"res->IsDisposed()");
            if !res.is_null() {
                ((**(res as *const *const OneByteResourceVtable)).delete)(res);
            }
        }
        for res in rt::values(
            VectorTwoByteResource::begin(&raw mut (*this).two_byte_resources).__i,
            VectorTwoByteResource::end(&raw mut (*this).two_byte_resources).__i,
        ) {
            check!(TwoByteResource::is_disposed(res), c"res->IsDisposed()");
            if !res.is_null() {
                ((**(res as *const *const TwoByteResourceVtable)).delete)(res);
            }
        }
        VectorTwoByteResource::destroy(&raw mut (*this).two_byte_resources);
        VectorOneByteResource::destroy(&raw mut (*this).one_byte_resources);
    }

    #[inline]
    pub unsafe fn create_one_byte_usize(
        this: *mut Self,
        data: *const i8,
        length: usize,
        copy: bool,
    ) -> *mut OneByteResource {
        let res = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(if copy { str_dup(data) } else { data }, length),
        );
        Self::register(this, res);
        res
    }

    #[inline]
    pub unsafe fn create_one_byte(this: *mut Self, data: *const i8, copy: bool) -> *mut OneByteResource {
        Self::create_one_byte_usize(this, data, rt::strlen(data), copy)
    }

    #[inline]
    pub unsafe fn create_two_byte(this: *mut Self, data: *const u16, length: usize) -> *mut TwoByteResource {
        let res = rt::new_at(
            rt::operator_new(size_of::<TwoByteResource>()) as *mut TwoByteResource,
            TwoByteResource::new(data, length),
        );
        Self::register_two_byte_resource(this, res);
        res
    }

    #[inline]
    pub unsafe fn create_two_byte_vector(this: *mut Self, mut vector: Vector<u16>, copy: bool) -> *mut TwoByteResource {
        if copy {
            {
                rt::temp!(t, UniqueArray<u16>);
                rt::temp!(t_2, UniquePtrU16ArrayU16);
                unique_copy_of_2::<u16, Vector<u16>, Vector<u16>>(t.p(), vector);
                *t_2.p() = <UniqueArray<u16>>::release_data(t.live());
                vector = vector_of_with_size::<*mut u16, Vector<u16>>(
                    UniquePtrU16ArrayU16::release(t_2.live()),
                    vector.size(),
                );
            }
        }
        Self::create_two_byte(this, vector.data(), vector.size())
    }

    #[inline]
    pub unsafe fn register(this: *mut Self, res: *mut OneByteResource) {
        VectorOneByteResource::push_back(&raw mut (*this).one_byte_resources, res);
    }

    #[inline]
    pub unsafe fn register_two_byte_resource(this: *mut Self, res: *mut TwoByteResource) {
        VectorTwoByteResource::push_back(&raw mut (*this).two_byte_resources, res);
    }
}

impl rt::Destroy for ExternalResourceFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalResourceFactory) { ExternalResourceFactory::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestStringShareTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestStringShareTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<isolate::Isolate>()));
        rt::scoped!(ExternalResourceFactory, resource_factory = ExternalResourceFactory::new());
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let factory = isolate::Isolate::factory(i_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // A longer string so that concatenated to itself, the result is >
        // ConsString::MIN_LENGTH.
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = Vector::<u16>::with_data(&raw mut raw_two_byte as *mut u16, 3);
        // Strings are flattened then copied if the flatten didn't already create a
        // new copy.

        // Old strings.
        let one_byte_seq = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Old,
        );
        let two_byte_seq = Factory::new_string_from_two_byte(factory, two_byte.to_u16_vector(), AllocationType::Old)
            .to_handle_checked();
        check!(!String::is_shared(one_byte_seq.arrow().arrow()), c"!one_byte_seq->IsShared()");
        check!(!String::is_shared(two_byte_seq.arrow().arrow()), c"!two_byte_seq->IsShared()");
        let shared_one_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, one_byte_seq));
        let shared_two_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, two_byte_seq));
        check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::<String>::from_handle(one_byte_seq));
        check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::<String>::from_handle(two_byte_seq));
        // Internalized strings.
        let one_byte_seq = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Old,
        );
        let two_byte_seq = Factory::new_string_from_two_byte(factory, two_byte.to_u16_vector(), AllocationType::Old)
            .to_handle_checked();
        check!(!String::is_shared(one_byte_seq.arrow().arrow()), c"!one_byte_seq->IsShared()");
        check!(!String::is_shared(two_byte_seq.arrow().arrow()), c"!two_byte_seq->IsShared()");
        let one_byte_intern = Factory::internalize_string_string(factory, one_byte_seq);
        let two_byte_intern = Factory::internalize_string_string(factory, two_byte_seq);
        check!(!String::is_shared(one_byte_intern.arrow().arrow()), c"!one_byte_intern->IsShared()");
        check!(!String::is_shared(two_byte_intern.arrow().arrow()), c"!two_byte_intern->IsShared()");
        let shared_one_byte_intern = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, one_byte_intern));
        let shared_two_byte_intern = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, two_byte_intern));
        check_shared_string_is_equal_copy(shared_one_byte_intern, DirectHandle::<String>::from_handle(one_byte_intern));
        check_shared_string_is_equal_copy(shared_two_byte_intern, DirectHandle::<String>::from_handle(two_byte_intern));
        // External strings.
        let one_byte_ext = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Old,
        );
        let two_byte_ext = Factory::new_string_from_two_byte(factory, two_byte.to_u16_vector(), AllocationType::Old)
            .to_handle_checked();
        let one_byte_res =
            ExternalResourceFactory::create_one_byte(&raw mut resource_factory, RAW_ONE_BYTE.p() as *const i8, true);
        let two_byte_res = ExternalResourceFactory::create_two_byte_vector(&raw mut resource_factory, two_byte, true);
        check!(
            String::make_external_external_one_byte_string_resource(
                i_isolate,
                DirectHandle::<String>::from_handle(one_byte_ext),
                one_byte_res as *mut ExternalOneByteStringResource
            ),
            c"String::MakeExternal(i_isolate, one_byte_ext, one_byte_res)"
        );
        check!(
            String::make_external(
                i_isolate,
                DirectHandle::<String>::from_handle(two_byte_ext),
                two_byte_res as *mut ExternalStringResource
            ),
            c"String::MakeExternal(i_isolate, two_byte_ext, two_byte_res)"
        );
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_bool() {
            Heap::collect_garbage_shared(
                isolate::Isolate::heap(i_isolate),
                isolate::Isolate::main_thread_local_heap(i_isolate),
                GarbageCollectionReason::Testing,
            );
        }
        check!(is_external_string_heap_object(one_byte_ext.deref().base), c"IsExternalString(*one_byte_ext)");
        check!(is_external_string_heap_object(two_byte_ext.deref().base), c"IsExternalString(*two_byte_ext)");
        check!(!String::is_shared(one_byte_ext.arrow().arrow()), c"!one_byte_ext->IsShared()");
        check!(!String::is_shared(two_byte_ext.arrow().arrow()), c"!two_byte_ext->IsShared()");
        let shared_one_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, one_byte_ext));
        let shared_two_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, two_byte_ext));
        check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::<String>::from_handle(one_byte_ext));
        check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::<String>::from_handle(two_byte_ext));
        if !FlagValues::SINGLE_GENERATION.to_bool() {
            // Young strings
            let young_one_byte_seq = FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                RAW_ONE_BYTE.p() as *const i8,
                AllocationType::Young,
            );
            let young_two_byte_seq =
                Factory::new_string_from_two_byte(factory, two_byte.to_u16_vector(), AllocationType::Young)
                    .to_handle_checked();
            check!(
                HeapLayout::in_young_generation_heap_object(young_one_byte_seq.deref().base),
                c"HeapLayout::InYoungGeneration(*young_one_byte_seq)"
            );
            check!(
                HeapLayout::in_young_generation_heap_object(young_two_byte_seq.deref().base),
                c"HeapLayout::InYoungGeneration(*young_two_byte_seq)"
            );
            check!(!String::is_shared(young_one_byte_seq.arrow().arrow()), c"!young_one_byte_seq->IsShared()");
            check!(!String::is_shared(young_two_byte_seq.arrow().arrow()), c"!young_two_byte_seq->IsShared()");
            let shared_one_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, young_one_byte_seq));
            let shared_two_byte = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, young_two_byte_seq));
            check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::<String>::from_handle(young_one_byte_seq));
            check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::<String>::from_handle(young_two_byte_seq));
        }
        if !FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_bool() {
            // Thin strings
            let one_byte_seq1 = FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                RAW_ONE_BYTE.p() as *const i8,
                AllocationType::Young,
            );
            let one_byte_seq2 = FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                RAW_ONE_BYTE.p() as *const i8,
                AllocationType::Young,
            );
            check!(!String::is_shared(one_byte_seq1.arrow().arrow()), c"!one_byte_seq1->IsShared()");
            check!(!String::is_shared(one_byte_seq2.arrow().arrow()), c"!one_byte_seq2->IsShared()");
            Factory::internalize_string_string(factory, one_byte_seq1);
            Factory::internalize_string_string(factory, one_byte_seq2);
            check!(StringShape::new(one_byte_seq2.deref()).is_thin(), c"StringShape(*one_byte_seq2).IsThin()");
            let shared = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, one_byte_seq2));
            check_shared_string_is_equal_copy(shared, DirectHandle::<String>::from_handle(one_byte_seq2));
        }
        // Cons strings
        let one_byte_seq1 = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Young,
        );
        let one_byte_seq2 = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Young,
        );
        check!(!String::is_shared(one_byte_seq1.arrow().arrow()), c"!one_byte_seq1->IsShared()");
        check!(!String::is_shared(one_byte_seq2.arrow().arrow()), c"!one_byte_seq2->IsShared()");
        let cons = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            one_byte_seq1,
            one_byte_seq2,
            AllocationType::Young,
        )
        .to_handle_checked();
        check!(!String::is_shared(cons.arrow().arrow()), c"!cons->IsShared()");
        check!(is_cons_string(cons.deref().base), c"IsConsString(*cons)");
        let shared = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, cons));
        check_shared_string_is_equal_copy(shared, DirectHandle::<String>::from_handle(cons));
        // Sliced strings
        let one_byte_seq = FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            RAW_ONE_BYTE.p() as *const i8,
            AllocationType::Young,
        );
        check!(!String::is_shared(one_byte_seq.arrow().arrow()), c"!one_byte_seq->IsShared()");
        let sliced =
            Factory::new_sub_string_handle(factory, one_byte_seq, 1, String::length(one_byte_seq.arrow().arrow()));
        check!(!String::is_shared(sliced.arrow().arrow()), c"!sliced->IsShared()");
        check!(is_sliced_string_heap_object(sliced.deref().base), c"IsSlicedString(*sliced)");
        let shared = DirectHandle::<String>::from_handle(share_and_verify(i_isolate, sliced));
        check_shared_string_is_equal_copy(shared, DirectHandle::<String>::from_handle(sliced));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestStringShareTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringShare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                235,
            ),
            UniquePtrSharedStringsTestStringShareTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestStringShareTest>>(TestFactoryImplVtable::<SharedStringsTestStringShareTest>::new_shared_strings_test_string_share_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// A longer string so that concatenated to itself, the result is >
/// ConsString::MIN_LENGTH.
pub static RAW_ONE_BYTE: rt::Const<[i8; 56]> =
    rt::Const::new(rt::chars(b"Lorem ipsum dolor sit amet, consectetur adipiscing elit"));

impl SharedStringsTestStringShareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_STRING_SHARE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestStringShareTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestStringShareTest),
    pub delete: unsafe fn(*mut SharedStringsTestStringShareTest),
    pub set_up: unsafe fn(*mut SharedStringsTestStringShareTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestStringShareTest),
    pub test_body: unsafe fn(*mut SharedStringsTestStringShareTest),
    pub setup: unsafe fn(*mut SharedStringsTestStringShareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_STRING_SHARE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestStringShareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestStringShareTestVtable {
        destroy: SharedStringsTestStringShareTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestStringShareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestStringShareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInGlobalHandleTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestSharedStringInGlobalHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let factory = isolate::Isolate::factory(i_isolate);
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let shared_string = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foobar".as_ptr(),
            AllocationType::SharedOld,
        ));
        check!(
            HeapLayout::in_writable_shared_space(shared_string.deref().base),
            c"HeapLayout::InWritableSharedSpace(*shared_string)"
        );
        let lh_shared_string = Utils::to_local_string(shared_string);
        rt::scoped!(
            Global<v8_primitive::String>,
            gh_shared_string = Global::<v8_primitive::String>::with_isolate(
                MultiClientIsolateTest::main_isolate(&raw const test),
                lh_shared_string
            )
        );
        PersistentBase::<v8_primitive::String>::set_weak(&raw mut gh_shared_string.base);
        invoke_major_gc(i_isolate);
        check!(!gh_shared_string.base.base.is_empty(), c"!gh_shared_string.IsEmpty()");
    }
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_string_in_global_handle_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestSharedStringInGlobalHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedStringInGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                388,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                388,
            ),
            UniquePtrSharedStringsTestSharedStringInGlobalHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestSharedStringInGlobalHandleTest>>(TestFactoryImplVtable::<SharedStringsTestSharedStringInGlobalHandleTest>::new_shared_strings_test_shared_string_in_global_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTestSharedStringInGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInGlobalHandleTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest),
    pub delete: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest),
    pub set_up: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest),
    pub test_body: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest),
    pub setup: unsafe fn(*mut SharedStringsTestSharedStringInGlobalHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestSharedStringInGlobalHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestSharedStringInGlobalHandleTestVtable {
        destroy: SharedStringsTestSharedStringInGlobalHandleTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestSharedStringInGlobalHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestSharedStringInGlobalHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WakeupTask {
    pub base: CancelableTask,
    pub wakeup_counter: *mut i32,
}

impl WakeupTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CancelableTask::destroy(this as *mut CancelableTask); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate, wakeup_counter: *mut i32) {
        CancelableTask::construct(this as *mut CancelableTask, isolate);
        (*this).base.base_cancelable.vptr = &raw const WAKEUP_TASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_task.vptr = &raw const WAKEUP_TASK_VTABLE.0.1.slots as *const rt::Table;
        (*this).wakeup_counter = wakeup_counter;
    }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(this: *mut Self) { *(*this).wakeup_counter = (*(*this).wakeup_counter).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WakeupTaskVtable {
    pub destroy: unsafe fn(*mut WakeupTask),
    pub delete: unsafe fn(*mut WakeupTask),
    pub run: unsafe fn(*mut WakeupTask),
    pub run_internal: unsafe fn(*mut WakeupTask),
}

pub static WAKEUP_TASK_VTABLE: rt::Const<(rt::VTable<WakeupTaskVtable>, rt::VTable<TaskVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WakeupTaskVtable {
            destroy: WakeupTask::destroy,
            delete: |p0| unsafe {
                WakeupTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0| unsafe { CancelableTask::run(p0 as *mut CancelableTask) },
            run_internal: WakeupTask::run_internal,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WakeupTask, base.base_task) as isize),
        type_info: std::ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                WakeupTask::destroy((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)) as *mut WakeupTask)
            },
            delete: |p0| unsafe {
                WakeupTask::destroy((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)) as *mut WakeupTask);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)) as *mut rt::c_void);
            },
            run: |p0| unsafe {
                CancelableTask::run((p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)) as *mut CancelableTask)
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerIsolateThread {
    pub base: Thread,
    pub test: *mut MultiClientIsolateTest,
}

impl WorkerIsolateThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const i8, test: *mut MultiClientIsolateTest) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr = &raw const WORKER_ISOLATE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let client = MultiClientIsolateTest::new_client_isolate((*this).test);
        let i_client = client as *mut isolate::Isolate;
        let factory = isolate::Isolate::factory(i_client);
        rt::scoped!(Global<v8_primitive::String>, gh_shared_string = Global::<v8_primitive::String>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            {
                let _handle_scope = rt::scoped(HandleScope::new(i_client));
                let shared_string =
                    DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                        factory as *mut FactoryBase<Factory>,
                        c"foobar".as_ptr(),
                        AllocationType::SharedOld,
                    ));
                check!(
                    HeapLayout::in_writable_shared_space(shared_string.deref().base),
                    c"HeapLayout::InWritableSharedSpace(*shared_string)"
                );
                let lh_shared_string = Utils::to_local_string(shared_string);
                PersistentBase::<v8_primitive::String>::reset_with_isolate(
                    &raw mut gh_shared_string.base,
                    MultiClientIsolateTest::main_isolate((*this).test),
                    &raw const lh_shared_string,
                );
                PersistentBase::<v8_primitive::String>::set_weak(&raw mut gh_shared_string.base);
            }
            {
                // We need to invoke GC without stack, otherwise some objects may
                // survive.
                rt::object!(
                    no_stack_scanning =
                        DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap(i_client))
                );
                Heap::collect_garbage_shared(
                    isolate::Isolate::heap(i_client),
                    isolate::Isolate::main_thread_local_heap(i_client),
                    GarbageCollectionReason::Testing,
                );
            }
        }
        check!(gh_shared_string.base.base.is_empty(), c"gh_shared_string.IsEmpty()");
        Isolate::dispose(client);
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate((*this).test),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    MultiClientIsolateTest::i_main_isolate((*this).test),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_225_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerIsolateThreadVtable {
    pub destroy: unsafe fn(*mut WorkerIsolateThread),
    pub delete: unsafe fn(*mut WorkerIsolateThread),
    pub run: unsafe fn(*mut WorkerIsolateThread),
    pub notify_started_and_dispatch: unsafe fn(*mut WorkerIsolateThread),
    pub dispatch: unsafe fn(*mut WorkerIsolateThread),
}

impl rt::Destroy for WorkerIsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerIsolateThread) { WorkerIsolateThread::destroy(this) }
}

pub static WORKER_ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerIsolateThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkerIsolateThreadVtable {
            destroy: WorkerIsolateThread::destroy,
            delete: |p0| unsafe {
                WorkerIsolateThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: WorkerIsolateThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInClientGlobalHandleTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestSharedStringInClientGlobalHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(MultiClientIsolateTest::i_main_isolate(&raw const test))
        );
        rt::object!(thread = WorkerIsolateThread::construct(c"worker".as_ptr(), &raw mut test));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_string_in_client_global_handle_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestSharedStringInClientGlobalHandleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedStringInClientGlobalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                471,
            ),
            UniquePtrSharedStringsTestSharedStringInClientGlobalHandleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestSharedStringInClientGlobalHandleTest>>(TestFactoryImplVtable::<SharedStringsTestSharedStringInClientGlobalHandleTest>::new_shared_strings_test_shared_string_in_client_global_handle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTestSharedStringInClientGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInClientGlobalHandleTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest),
    pub delete: unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest),
    pub set_up: unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest),
    pub test_body: unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest),
    pub setup:
        unsafe fn(*mut SharedStringsTestSharedStringInClientGlobalHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestSharedStringInClientGlobalHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestSharedStringInClientGlobalHandleTestVtable {
        destroy: SharedStringsTestSharedStringInClientGlobalHandleTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestSharedStringInClientGlobalHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestSharedStringInClientGlobalHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForPagePromotions {
    pub base: Thread,
    pub test: *mut MultiClientIsolateTest,
    pub shared_string: *mut Handle<String>,
}

impl ClientIsolateThreadForPagePromotions {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        shared_string: *mut Handle<String>,
        witness: *const ManualGCScope,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr = &raw const CLIENT_ISOLATE_THREAD_FOR_PAGE_PROMOTIONS_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
        (*this).shared_string = shared_string;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        check_3!((*V8_FLAGS.p()).minor_ms, c"v8_flags.minor_ms");
        let client = MultiClientIsolateTest::new_client_isolate((*this).test);
        let i_client = client as *mut isolate::Isolate;
        let factory = isolate::Isolate::factory(i_client);
        let heap = isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let young_object = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            check!(
                HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address = HeapObject::address(young_object.arrow().arrow().arrow() as *const HeapObject);
            rt::scoped!(VectorFixedArrayHandleAllocator, handles = VectorFixedArrayHandleAllocator::new());
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            HeapInternalsBase::fill_current_page(
                this as *mut HeapInternalsBase,
                Heap::new_space(heap),
                &raw mut handles,
            );
            check!(!Heap::contains(heap, (*(*this).shared_string).deref().base), c"!heap->Contains(**shared_string_)");
            check!(
                Heap::shared_heap_contains(heap, (*(*this).shared_string).deref().base),
                c"heap->SharedHeapContains(**shared_string_)"
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                young_object.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl((*(*this).shared_string).deref().base.base),
                DEFAULT_MODE,
            );
            invoke_major_gc(i_client);
            Heap::complete_sweeping_full(heap, CompleteSweepingReason::Testing);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            check!(
                !HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            check!(Heap::contains(heap, young_object.deref().base), c"heap->Contains(*young_object)");
            check_eq_3!(
                young_object_address,
                HeapObject::address(young_object.arrow().arrow().arrow() as *const HeapObject),
                c"young_object_address == young_object->address()"
            );
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<
                CompressedObjectSlot,
                MainCage,
            >(young_object.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>);
            check!(RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::contains(MutablePage::from_heap_object(i_client, young_object.deref().base), slot.base.address()), c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        Isolate::dispose(client);
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate((*this).test),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    MultiClientIsolateTest::i_main_isolate((*this).test),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_375_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForPagePromotionsVtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub delete: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub run: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub notify_started_and_dispatch: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
    pub dispatch: unsafe fn(*mut ClientIsolateThreadForPagePromotions),
}

impl rt::Destroy for ClientIsolateThreadForPagePromotions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForPagePromotions) {
        ClientIsolateThreadForPagePromotions::destroy(this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_PAGE_PROMOTIONS_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForPagePromotionsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForPagePromotionsVtable {
        destroy: ClientIsolateThreadForPagePromotions::destroy,
        delete: |p0| unsafe {
            ClientIsolateThreadForPagePromotions::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ClientIsolateThreadForPagePromotions::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<isolate::Isolate>()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = isolate::Isolate::heap(shared_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            TEST_BODY_RAW_ONE_BYTE.p() as *const i8,
            AllocationType::SharedOld,
        );
        check!(Heap::contains(shared_heap, shared_string.deref().base), c"shared_heap->Contains(*shared_string)");
        rt::object!(
            thread = ClientIsolateThreadForPagePromotions::construct(
                c"worker".as_ptr(),
                &raw mut test,
                &raw mut shared_string,
                manual_gc_scope
            )
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_test_test_info() {
    *SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterOldToSharedForPromotedPageFromClient".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest>>(TestFactoryImplVtable::<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest>::new_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest),
    pub delete: unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest),
    pub set_up: unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest),
    pub test_body: unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTestVtable {
        destroy: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<isolate::Isolate>()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        // Prevent the incremental GC from finishing and finalizing in a
        // task.
        rt::object!(
            no_incremental_marking_task =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).incremental_marking_task, false)
        );
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = isolate::Isolate::heap(shared_isolate);
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = FactoryBase::<Factory>::new_string_from_ascii_checked(isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>, SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_BODY_RAW_ONE_BYTE.p() as *const i8, AllocationType::SharedOld);
        check!(Heap::contains(shared_heap, shared_string.deref().base), c"shared_heap->Contains(*shared_string)");
        // Start an incremental shared GC such that shared_string resides on an
        // evacuation candidate.
        force_evacuation_candidate(NormalPage::from_heap_object(shared_string.deref().base));
        let marking = Heap::incremental_marking(shared_heap);
        check!(IncrementalMarking::is_stopped(marking), c"marking->IsStopped()");
        {
            rt::object!(
                safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                    shared_isolate,
                    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
                )
            );
            GCTracer::start_cycle(
                Heap::tracer(shared_heap),
                GarbageCollector::MARK_COMPACTOR,
                GarbageCollectionReason::Testing,
                c"collector cctest".as_ptr(),
                GCTracerMarkingType::Incremental,
            );
            IncrementalMarking::start(
                marking,
                GarbageCollector::MARK_COMPACTOR,
                GarbageCollectionReason::Testing,
                c"testing".as_ptr(),
            );
        }
        rt::object!(
            thread = ClientIsolateThreadForPagePromotions::construct(
                c"worker".as_ptr(),
                &raw mut test,
                &raw mut shared_string,
                manual_gc_scope
            )
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_during_incremental_marking_test_test_info()
 {
    *SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 599);
            t_2.live()
        }, get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(), 599), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(), 599), UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest>>(TestFactoryImplVtable::<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest>::new_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_during_incremental_marking_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) = &raw const SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTestVtable {
    pub destroy:
        unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest),
    pub delete:
        unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest),
    pub set_up:
        unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest),
    pub tear_down:
        unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest),
    pub test_body:
        unsafe fn(*mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_VTABLE: rt::Const<(rt::VTable<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTestVtable { destroy: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest::destroy, delete: |p0| unsafe {
        SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForRetainingByRememberedSet {
    pub base: Thread,
    pub test: *mut MultiClientIsolateTest,
    pub weak_ref: *mut Persistent<v8_primitive::String>,
    pub client_isolate: *mut Isolate,
    pub wakeup_counter: i32,
}

impl ClientIsolateThreadForRetainingByRememberedSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        weak_ref: *mut Persistent<v8_primitive::String>,
        witness: *const ManualGCScope,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr =
            &raw const CLIENT_ISOLATE_THREAD_FOR_RETAINING_BY_REMEMBERED_SET_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
        (*this).weak_ref = weak_ref;
        (*this).wakeup_counter = 0;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        check_3!((*V8_FLAGS.p()).minor_ms, c"v8_flags.minor_ms");
        (*this).client_isolate = MultiClientIsolateTest::new_client_isolate((*this).test);
        let i_client = (*this).client_isolate as *mut isolate::Isolate;
        let factory = isolate::Isolate::factory(i_client);
        let heap = isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).client_isolate));
            let _scope = rt::scoped(HandleScope::new(i_client));
            let young_object = FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            );
            check!(
                HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address = HeapObject::address(young_object.arrow().arrow() as *const HeapObject);
            rt::scoped!(VectorFixedArrayHandleAllocator, handles = VectorFixedArrayHandleAllocator::new());
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            HeapInternalsBase::fill_current_page(
                this as *mut HeapInternalsBase,
                Heap::new_space(heap),
                &raw mut handles,
            );
            // Create a new to shared reference.
            check!(!(*(*this).weak_ref).base.base.is_empty(), c"!weak_ref_->IsEmpty()");
            let shared_string = Utils::open_handle(PersistentBase::<v8_primitive::String>::get(
                (*this).weak_ref as *const PersistentBase<v8_primitive::String>,
                (*this).client_isolate,
            ));
            check!(!Heap::contains(heap, shared_string.deref().base), c"!heap->Contains(*shared_string)");
            check!(
                Heap::shared_heap_contains(heap, shared_string.deref().base),
                c"heap->SharedHeapContains(*shared_string)"
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                young_object.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(shared_string.deref().base.base),
                DEFAULT_MODE,
            );
            invoke_major_gc(i_client);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            check!(
                !HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            check!(Heap::contains(heap, young_object.deref().base), c"heap->Contains(*young_object)");
            check_eq_3!(
                young_object_address,
                HeapObject::address(young_object.arrow().arrow() as *const HeapObject),
                c"young_object_address == young_object->address()"
            );
            // GC should still be in progress (unless heap verification is enabled).
            check_implies!(
                !FlagValues::VERIFY_HEAP.to_bool(),
                Heap::sweeping_in_progress(heap),
                c"!v8_flags.verify_heap implies heap->sweeping_in_progress()"
            );
            // Inform main thread that the client is set up and is doing a GC.
            TaskRunner::post_task(
                rt::scoped(Platform::get_foreground_task_runner(
                    V8::get_current_platform(),
                    MultiClientIsolateTest::main_isolate((*this).test),
                ))
                .0
                .arrow(),
                UniquePtrTask::from_unique_ptr_wakeup_task(
                    &mut rt::scoped(make_unique_0_wakeup_task(
                        MultiClientIsolateTest::i_main_isolate((*this).test),
                        MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_483_VALUE.p() }),
            );
            // We need to ensure that the shared GC does not scan the stack for this
            // client, otherwise some objects may survive.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            // Wait for main thread to do a shared GC.
            while (*this).wakeup_counter < 1 {
                pump_message_loop(V8::get_current_platform(), Self::isolate(this), MessageLoopBehavior::WaitForWork);
            }
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<
                CompressedObjectSlot,
                MainCage,
            >(young_object.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>);
            check!(RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::contains(MutablePage::from_heap_object(i_client, young_object.deref().base), slot.base.address()), c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        Isolate::dispose((*this).client_isolate);
        // Inform main thread that client is finished.
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate((*this).test),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    MultiClientIsolateTest::i_main_isolate((*this).test),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_111_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).client_isolate }

    #[inline]
    pub unsafe fn wakeup_counter(this: *mut Self) -> *mut i32 { &raw mut (*this).wakeup_counter }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForRetainingByRememberedSetVtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub delete: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub run: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub notify_started_and_dispatch: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
    pub dispatch: unsafe fn(*mut ClientIsolateThreadForRetainingByRememberedSet),
}

impl rt::Destroy for ClientIsolateThreadForRetainingByRememberedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForRetainingByRememberedSet) {
        ClientIsolateThreadForRetainingByRememberedSet::destroy(this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_RETAINING_BY_REMEMBERED_SET_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForRetainingByRememberedSetVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForRetainingByRememberedSetVtable {
        destroy: ClientIsolateThreadForRetainingByRememberedSet::destroy,
        delete: |p0| unsafe {
            ClientIsolateThreadForRetainingByRememberedSet::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ClientIsolateThreadForRetainingByRememberedSet::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        if !(*V8_FLAGS.p()).minor_ms.to_bool() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<isolate::Isolate>()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let isolate = MultiClientIsolateTest::main_isolate(&raw const test);
        let i_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let shared_isolate = isolate::Isolate::shared_space_isolate(i_isolate);
        let shared_heap = isolate::Isolate::heap(shared_isolate);
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(shared_heap));
        // Create two weak references to Strings. One should die, the other should be
        // kept alive by the client isolate.
        rt::scoped!(Persistent<v8_primitive::String>, live_weak_ref = Persistent::<v8_primitive::String>::new());
        rt::scoped!(Persistent<v8_primitive::String>, dead_weak_ref = Persistent::<v8_primitive::String>::new());
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let live_shared_string =
                DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                        as *const i8,
                    AllocationType::SharedOld,
                ));
            check!(
                Heap::contains(shared_heap, live_shared_string.deref().base),
                c"shared_heap->Contains(*live_shared_string)"
            );
            PersistentBase::<v8_primitive::String>::reset_with_isolate(
                &raw mut live_weak_ref.base,
                isolate,
                &Utils::to_local_string(live_shared_string),
            );
            PersistentBase::<v8_primitive::String>::set_weak(&raw mut live_weak_ref.base);
            let dead_shared_string =
                DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                    SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                        as *const i8,
                    AllocationType::SharedOld,
                ));
            check!(
                Heap::contains(shared_heap, dead_shared_string.deref().base),
                c"shared_heap->Contains(*dead_shared_string)"
            );
            PersistentBase::<v8_primitive::String>::reset_with_isolate(
                &raw mut dead_weak_ref.base,
                isolate,
                &Utils::to_local_string(dead_shared_string),
            );
            PersistentBase::<v8_primitive::String>::set_weak(&raw mut dead_weak_ref.base);
        }
        rt::object!(
            thread = ClientIsolateThreadForRetainingByRememberedSet::construct(
                c"worker".as_ptr(),
                &raw mut test,
                &raw mut live_weak_ref,
                manual_gc_scope
            )
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        // Wait for client isolate to allocate objects and start a GC.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        // Do shared GC. The live weak ref should be kept alive via an OLD_TO_SHARED
        // slot in the client isolate.
        check!(!live_weak_ref.base.base.is_empty(), c"!live_weak_ref.IsEmpty()");
        check!(!dead_weak_ref.base.base.is_empty(), c"!dead_weak_ref.IsEmpty()");
        collect_shared_garbage(isolate::Isolate::heap(i_isolate));
        check!(!live_weak_ref.base.base.is_empty(), c"!live_weak_ref.IsEmpty()");
        check!(dead_weak_ref.base.base.is_empty(), c"dead_weak_ref.IsEmpty()");
        // Inform client that shared GC is finished.
        rt::scoped!(
            UniquePtrWakeupTask,
            thread_wakeup_task = make_unique_0_wakeup_task(
                ClientIsolateThreadForRetainingByRememberedSet::isolate(thread) as *mut isolate::Isolate,
                ClientIsolateThreadForRetainingByRememberedSet::wakeup_counter(thread)
            )
        );
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                ClientIsolateThreadForRetainingByRememberedSet::isolate(thread),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(&raw mut thread_wakeup_task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_198_VALUE.p() }),
        );
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 2 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_object_retained_by_client_remembered_set_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestSharedObjectRetainedByClientRememberedSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedObjectRetainedByClientRememberedSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                761,
            ),
            UniquePtrSharedStringsTestSharedObjectRetainedByClientRememberedSetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestSharedObjectRetainedByClientRememberedSetTest>>(TestFactoryImplVtable::<SharedStringsTestSharedObjectRetainedByClientRememberedSetTest>::new_shared_strings_test_shared_object_retained_by_client_remembered_set_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<
    [i8; 4],
> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedObjectRetainedByClientRememberedSetTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest),
    pub delete: unsafe fn(*mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest),
    pub set_up: unsafe fn(*mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest),
    pub test_body: unsafe fn(*mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestSharedObjectRetainedByClientRememberedSetTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestSharedObjectRetainedByClientRememberedSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestSharedObjectRetainedByClientRememberedSetTestVtable {
        destroy: SharedStringsTestSharedObjectRetainedByClientRememberedSetTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestSharedObjectRetainedByClientRememberedSetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestSharedObjectRetainedByClientRememberedSetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress1424955ClientIsolateThread {
    pub base: Thread,
    pub test: *mut MultiClientIsolateTest,
    pub client_isolate: *mut Isolate,
    pub wakeup_counter: i32,
}

impl Regress1424955ClientIsolateThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const i8, test: *mut MultiClientIsolateTest) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr = &raw const REGRESS1424955_CLIENT_ISOLATE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
        (*this).wakeup_counter = 0;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        (*this).client_isolate = MultiClientIsolateTest::new_client_isolate((*this).test);
        let i_client = (*this).client_isolate as *mut isolate::Isolate;
        let i_client_heap = isolate::Isolate::heap(i_client);
        let factory = isolate::Isolate::factory(i_client);
        {
            // Allocate an object so that there is work for the sweeper. Otherwise,
            // starting a minor GC after a full GC may finalize sweeping since it is
            // out of work.
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).client_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            FactoryBase::<Factory>::new_fixed_array(
                factory as *mut FactoryBase<Factory>,
                64,
                AllocationType::Old,
                AllocationHint::new(),
            );
            // Start sweeping.
            invoke_major_gc(i_client);
            check!(Heap::sweeping_in_progress(i_client_heap), c"i_client_heap->sweeping_in_progress()");
            // Inform the initiator thread it's time to request a global safepoint.
            TaskRunner::post_task(
                rt::scoped(Platform::get_foreground_task_runner(
                    V8::get_current_platform(),
                    MultiClientIsolateTest::main_isolate((*this).test),
                ))
                .0
                .arrow(),
                UniquePtrTask::from_unique_ptr_wakeup_task(
                    &mut rt::scoped(make_unique_0_wakeup_task(
                        MultiClientIsolateTest::i_main_isolate((*this).test),
                        MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_529_VALUE.p() }),
            );
            // Wait for the initiator thread to request a global safepoint.
            while !GlobalSafepoint::is_requested_for_testing(isolate::Isolate::global_safepoint(
                isolate::Isolate::shared_space_isolate(i_client),
            )) {
                OS::sleep(TimeDelta::from_milliseconds(1));
            }
            // Start a minor GC. This will cause this client isolate to join the
            // global safepoint. At which point, the initiator isolate will try to
            // finalize sweeping on behalf of this client isolate.
            invoke_minor_gc(i_client);
        }
        // Wait for the initiator isolate to finish the shared GC.
        while (*this).wakeup_counter < 1 {
            pump_message_loop(V8::get_current_platform(), (*this).client_isolate, MessageLoopBehavior::WaitForWork);
        }
        Isolate::dispose((*this).client_isolate);
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate((*this).test),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    MultiClientIsolateTest::i_main_isolate((*this).test),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_579_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).client_isolate }

    #[inline]
    pub unsafe fn wakeup_counter(this: *mut Self) -> *mut i32 { &raw mut (*this).wakeup_counter }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress1424955ClientIsolateThreadVtable {
    pub destroy: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub delete: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub run: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub notify_started_and_dispatch: unsafe fn(*mut Regress1424955ClientIsolateThread),
    pub dispatch: unsafe fn(*mut Regress1424955ClientIsolateThread),
}

impl rt::Destroy for Regress1424955ClientIsolateThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut Regress1424955ClientIsolateThread) { Regress1424955ClientIsolateThread::destroy(this) }
}

pub static REGRESS1424955_CLIENT_ISOLATE_THREAD_VTABLE: rt::Const<(
    rt::VTable<Regress1424955ClientIsolateThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Regress1424955ClientIsolateThreadVtable {
        destroy: Regress1424955ClientIsolateThread::destroy,
        delete: |p0| unsafe {
            Regress1424955ClientIsolateThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: Regress1424955ClientIsolateThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

/// TOOD(pthier): This test doesn't belong here. It should be moved to
/// shared-heap testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegress1424955Test {
    pub base: SharedStringsTest,
}

impl SharedStringsTestRegress1424955Test {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        // When heap verification is enabled, sweeping is finalized in the atomic
        // pause. This issue requires that sweeping is still in progress after the
        // atomic pause is finished.
        if FlagValues::VERIFY_HEAP.to_bool() {
            return;
        }
        rt::object!(shared_heap = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_heap, true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(std::ptr::null_mut::<isolate::Isolate>()));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(thread = Regress1424955ClientIsolateThread::construct(c"worker".as_ptr(), &raw mut test));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        // Wait for client thread to start sweeping.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        // Client isolate waits for this isolate to request a global safepoint and
        // then triggers a minor GC.
        collect_shared_garbage(isolate::Isolate::heap(MultiClientIsolateTest::i_main_isolate(&raw const test)));
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                Regress1424955ClientIsolateThread::isolate(thread),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    Regress1424955ClientIsolateThread::isolate(thread) as *mut isolate::Isolate,
                    Regress1424955ClientIsolateThread::wakeup_counter(thread),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_609_VALUE.p() }),
        );
        // Wait for client isolate to finish the minor GC and dispose of its isolate.
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 2 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_REGRESS1424955_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_regress1424955_test_test_info() {
    *SHARED_STRINGS_TEST_REGRESS1424955_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestRegress1424955Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress1424955".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                919,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                919,
            ),
            UniquePtrSharedStringsTestRegress1424955Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestRegress1424955Test>>(TestFactoryImplVtable::<SharedStringsTestRegress1424955Test>::new_shared_strings_test_regress1424955_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTestRegress1424955Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_REGRESS1424955_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TOOD(pthier): This test doesn't belong here. It should be moved to
        // shared-heap testing.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegress1424955TestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestRegress1424955Test),
    pub delete: unsafe fn(*mut SharedStringsTestRegress1424955Test),
    pub set_up: unsafe fn(*mut SharedStringsTestRegress1424955Test),
    pub tear_down: unsafe fn(*mut SharedStringsTestRegress1424955Test),
    pub test_body: unsafe fn(*mut SharedStringsTestRegress1424955Test),
    pub setup: unsafe fn(*mut SharedStringsTestRegress1424955Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_REGRESS1424955_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestRegress1424955TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestRegress1424955TestVtable {
        destroy: SharedStringsTestRegress1424955Test::destroy,
        delete: |p0| unsafe {
            SharedStringsTestRegress1424955Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestRegress1424955Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This client isolate thread and the following test are equivalent to
/// `HeapTest.ConservativePinningScopeMarkCompactRetainsObjectReachableFromStack`
/// in heap-unittest.cc but for client isolates and shared heap GCs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForConservativePinningScope {
    pub base: Thread,
    pub test: *mut MultiClientIsolateTest,
}

impl ClientIsolateThreadForConservativePinningScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *const i8,
        test: *mut MultiClientIsolateTest,
        witness: *const ManualGCScope,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(name, 0));
        (*this).base.vptr =
            &raw const CLIENT_ISOLATE_THREAD_FOR_CONSERVATIVE_PINNING_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).test = test;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let client = MultiClientIsolateTest::new_client_isolate((*this).test);
        let i_client = client as *mut isolate::Isolate;
        let shared_isolate = isolate::Isolate::shared_space_isolate(i_client);
        let shared_heap = isolate::Isolate::heap(shared_isolate);
        let factory = isolate::Isolate::factory(i_client);
        let heap = isolate::Isolate::heap(i_client);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            rt::object!(conservative_pinning_scope = ConservativePinningScope::construct(heap));
            // The main isolate's conservative stack visitor will find this on the
            // client isolate's stack, so `object` will be retained and not move
            // during GC.
            // Use a `Global` to check whether `object` is actually retained. There
            // should be no other references to it.
            rt::scoped!(Global<v8_primitive::String>, global = Global::<v8_primitive::String>::new());
            let object_address: usize = {
                let _nested_handle_scope = rt::scoped(HandleScope::new(i_client));
                let shared_string = FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    RUN_RAW_ONE_BYTE.p() as *const i8,
                    AllocationType::SharedOld,
                );
                check!(
                    Heap::contains(shared_heap, shared_string.deref().base),
                    c"shared_heap->Contains(*shared_string)"
                );
                // Set a weak Global reference to `str` to check that it isn't
                // reclaimed. Scavenger should not strongify weak Globals.
                PersistentBase::<v8_primitive::String>::reset_with_isolate(
                    &raw mut global.base,
                    client,
                    &Utils::to_local::<String, v8_primitive::String>(shared_string),
                );
                PersistentBase::<v8_primitive::String>::set_weak(&raw mut global.base);
                HeapObject::address(shared_string.arrow().arrow() as *const HeapObject)
            };
            check!(!global.base.base.is_empty(), c"!global.IsEmpty()");
            check!(PersistentBase::<v8_primitive::String>::is_weak(&raw const global.base), c"global.IsWeak()");
            Heap::collect_garbage_shared(
                isolate::Isolate::heap(i_client),
                isolate::Isolate::main_thread_local_heap(i_client),
                GarbageCollectionReason::Testing,
            );
            check!(PersistentBase::<v8_primitive::String>::is_weak(&raw const global.base), c"global.IsWeak()");
            check!(!global.base.base.is_empty(), c"!global.IsEmpty()");
            // Make sure `object_address` isn't optimized away.
            check_eq_3!(
                HeapObject::address(
                    Utils::open_direct_handle_string(Local::<v8_primitive::String>::deref(&PersistentBase::<
                        v8_primitive::String,
                    >::get(
                        &raw const global.base,
                        client
                    )))
                    .deref()
                    .arrow() as *const HeapObject
                ),
                object_address,
                c"(*Utils::OpenDirectHandle(*global.Get(client)))->address() == object_address"
            );
        }
        Isolate::dispose(client);
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate((*this).test),
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr_wakeup_task(
                &mut rt::scoped(make_unique_0_wakeup_task(
                    MultiClientIsolateTest::i_main_isolate((*this).test),
                    MultiClientIsolateTest::main_isolate_wakeup_counter((*this).test),
                ))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_117_VALUE.p() }),
        );
    }
}

pub static RUN_RAW_ONE_BYTE: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForConservativePinningScopeVtable {
    pub destroy: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub delete: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub run: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub notify_started_and_dispatch: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
    pub dispatch: unsafe fn(*mut ClientIsolateThreadForConservativePinningScope),
}

impl rt::Destroy for ClientIsolateThreadForConservativePinningScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ClientIsolateThreadForConservativePinningScope) {
        ClientIsolateThreadForConservativePinningScope::destroy(this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_CONSERVATIVE_PINNING_SCOPE_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForConservativePinningScopeVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ClientIsolateThreadForConservativePinningScopeVtable {
        destroy: ClientIsolateThreadForConservativePinningScope::destroy,
        delete: |p0| unsafe {
            ClientIsolateThreadForConservativePinningScope::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ClientIsolateThreadForConservativePinningScope::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestConservativePinningScopeInClientIsolateTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestConservativePinningScopeInClientIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        // `v8_flags.conservative_stack_scanning` is constexpr in some builds.
        if (*V8_FLAGS.p()).conservative_stack_scanning.to_bool() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        rt::object!(
            no_scavenger_conservative_object_pinning =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).scavenger_conservative_object_pinning, false)
        );
        rt::object!(
            no_precise_object_pinning =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).precise_object_pinning, false)
        );
        rt::object!(
            no_scavenger_precise_object_pinning =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).scavenger_precise_object_pinning, false)
        );
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(MultiClientIsolateTest::i_main_isolate(&raw const test))
        );
        rt::object!(
            thread = ClientIsolateThreadForConservativePinningScope::construct(
                c"worker".as_ptr(),
                &raw mut test,
                manual_gc_scope
            )
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        while *MultiClientIsolateTest::main_isolate_wakeup_counter(&raw mut test) < 1 {
            pump_message_loop(
                V8::get_current_platform(),
                MultiClientIsolateTest::main_isolate(&raw const test),
                MessageLoopBehavior::WaitForWork,
            );
        }
        Thread::join(thread as *mut Thread);
    }
}

pub static SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_conservative_pinning_scope_in_client_isolate_test_test_info() {
    *SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestConservativePinningScopeInClientIsolateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativePinningScopeInClientIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1029,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1029,
            ),
            UniquePtrSharedStringsTestConservativePinningScopeInClientIsolateTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedStringsTestConservativePinningScopeInClientIsolateTest>,
                >(TestFactoryImplVtable::<
                    SharedStringsTestConservativePinningScopeInClientIsolateTest,
                >::new_shared_strings_test_conservative_pinning_scope_in_client_isolate_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTestConservativePinningScopeInClientIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestConservativePinningScopeInClientIsolateTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestConservativePinningScopeInClientIsolateTest),
    pub delete: unsafe fn(*mut SharedStringsTestConservativePinningScopeInClientIsolateTest),
    pub set_up: unsafe fn(*mut SharedStringsTestConservativePinningScopeInClientIsolateTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestConservativePinningScopeInClientIsolateTest),
    pub test_body: unsafe fn(*mut SharedStringsTestConservativePinningScopeInClientIsolateTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestConservativePinningScopeInClientIsolateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestConservativePinningScopeInClientIsolateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestConservativePinningScopeInClientIsolateTestVtable {
        destroy: SharedStringsTestConservativePinningScopeInClientIsolateTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestConservativePinningScopeInClientIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestConservativePinningScopeInClientIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestInternalizeWithoutSharedStringTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = isolate::Isolate::factory(main_isolate);
        let _handle_scope = rt::scoped(HandleScope::new(main_isolate));
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = ConstVector::<u16>::with_data(&raw mut raw_two_byte as *const u16, 3);
        // Old generation 1- and 2-byte seq strings are in-place internalizable, but
        // not shared without shared string table.
        let old_one_byte_seq =
            DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
                main_factory as *mut FactoryBase<Factory>,
                SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                    as *const i8,
                AllocationType::Old,
            ));
        check!(!String::is_shared(old_one_byte_seq.arrow().arrow().arrow()), c"!old_one_byte_seq->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(old_one_byte_seq.deref().base),
            c"!HeapLayout::InAnySharedSpace(*old_one_byte_seq)"
        );
        let old_two_byte_seq = DirectHandle::<String>::from_handle(
            Factory::new_string_from_two_byte(main_factory, two_byte, AllocationType::Old).to_handle_checked(),
        );
        check!(!String::is_shared(old_two_byte_seq.arrow().arrow().arrow()), c"!old_two_byte_seq->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(old_two_byte_seq.deref().base),
            c"!HeapLayout::InAnySharedSpace(*old_two_byte_seq)"
        );
        // Internalized strings are not shared without shared string table.
        let seed = HashSeed::from_isolate(main_isolate);
        let one_byte_intern = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::new_one_byte_internalized_string::<isolate::Isolate>(
                main_factory as *mut FactoryBase<Factory>,
                one_byte_vector(
                    SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                        as *const i8,
                ),
                StringHasher::hash_sequential_string_i8(
                    SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                        as *const i8,
                    3,
                    seed,
                    std::ptr::null_mut::<optional<bool>>(),
                ),
            ),
        );
        check!(!String::is_shared(one_byte_intern.arrow().arrow().arrow()), c"!one_byte_intern->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(one_byte_intern.deref().base),
            c"!HeapLayout::InAnySharedSpace(*one_byte_intern)"
        );
        let two_byte_intern = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::new_two_byte_internalized_string::<isolate::Isolate>(
                main_factory as *mut FactoryBase<Factory>,
                two_byte,
                StringHasher::hash_sequential_string::<u16>(
                    &raw mut raw_two_byte as *const u16,
                    3,
                    seed,
                    std::ptr::null_mut::<optional<bool>>(),
                ),
            ),
        );
        check!(!String::is_shared(two_byte_intern.arrow().arrow().arrow()), c"!two_byte_intern->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(two_byte_intern.deref().base),
            c"!HeapLayout::InAnySharedSpace(*two_byte_intern)"
        );
    }
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_internalize_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestInternalizeWithoutSharedStringTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1059,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1059,
            ),
            UniquePtrSharedStringsTestInternalizeWithoutSharedStringTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestInternalizeWithoutSharedStringTableTest>>(TestFactoryImplVtable::<SharedStringsTestInternalizeWithoutSharedStringTableTest>::new_shared_strings_test_internalize_without_shared_string_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> =
    rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestInternalizeWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeWithoutSharedStringTableTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest),
    pub delete: unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest),
    pub set_up: unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest),
    pub test_body: unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest),
    pub setup:
        unsafe fn(*mut SharedStringsTestInternalizeWithoutSharedStringTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestInternalizeWithoutSharedStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestInternalizeWithoutSharedStringTableTestVtable {
        destroy: SharedStringsTestInternalizeWithoutSharedStringTableTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestInternalizeWithoutSharedStringTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestInternalizeWithoutSharedStringTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::scoped!(
            IsolateParkOnDisposeWrapper,
            isolate_wrapper = IsolateParkOnDisposeWrapper::new(
                MultiClientIsolateTest::new_client_isolate(&raw mut test),
                MultiClientIsolateTest::main_isolate(&raw const test)
            )
        );
        let mut main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let mut main_factory = isolate::Isolate::factory(main_isolate);
        let client_isolate = isolate_wrapper.isolate as *mut isolate::Isolate;
        let client_factory = isolate::Isolate::factory(client_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        let _client_scope = rt::scoped(HandleScope::new(client_isolate));
        let mut shared_string = DirectHandle::<String>::new();
        let mut main_internalized = DirectHandle::<String>::new();
        // Park the client isolate while we do work on the main isolate. Otherwise we
        // could get a deadlock when a global safepoint is requested.
        LocalIsolate::execute_main_thread_while_parked::<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >(
            isolate::Isolate::main_thread_local_isolate(client_isolate),
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
                shared_string: &raw mut shared_string,
                main_isolate: &raw mut main_isolate,
                main_factory: &raw mut main_factory,
                main_internalized: &raw mut main_internalized,
            },
        );
        // Internalize shared string on client isolate.
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate_wrapper.isolate));
            let client_internalized = Factory::internalize_string_direct_handle_string(client_factory, shared_string);
            // Internalized string is not shared.
            check!(
                !String::is_shared(client_internalized.arrow().arrow().arrow()),
                c"!client_internalized->IsShared()"
            );
            check!(
                !HeapLayout::in_any_shared_space(client_internalized.deref().base),
                c"!HeapLayout::InAnySharedSpace(*client_internalized)"
            );
            // Shared string is still shared.
            check!(String::is_shared(shared_string.arrow().arrow().arrow()), c"shared_string->IsShared()");
            check!(
                HeapLayout::in_any_shared_space(shared_string.deref().base),
                c"HeapLayout::InAnySharedSpace(*shared_string)"
            );
            // Both have the same, valid hash.
            check!(
                Name::is_hash_field_computed(
                    Name::raw_hash_field(shared_string.arrow().arrow().arrow() as *const Name)
                ),
                c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
            );
            check!(
                Name::is_hash_field_computed(Name::raw_hash_field(
                    client_internalized.arrow().arrow().arrow() as *const Name
                )),
                c"String::IsHashFieldComputed(client_internalized->raw_hash_field())"
            );
            check_eq_2!(
                Name::hash(shared_string.arrow().arrow().arrow() as *const Name),
                Name::hash(client_internalized.arrow().arrow().arrow() as *const Name),
                c"shared_string->hash() == client_internalized->hash()"
            );
            // Internalized strings on client and main isolate are not the same object.
            check!(!client_internalized.equals(main_internalized), c"!client_internalized.equals(main_internalized)");
            let _cmp = cmp_ne_impl_string(client_internalized.deref(), main_internalized.deref());
            rt::check!(_cmp, v8_fatal, c"*client_internalized != *main_internalized");
            // Internalized strings on client and main isolate are not comparable.
            check!(
                !String::equals(client_internalized.arrow().arrow().arrow(), main_internalized.deref()),
                c"!client_internalized->Equals(*main_internalized)"
            );
        }
    }
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_internalize_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestInternalizeSharedWithoutSharedStringTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1104,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1104,
            ),
            UniquePtrSharedStringsTestInternalizeSharedWithoutSharedStringTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestInternalizeSharedWithoutSharedStringTableTest>>(TestFactoryImplVtable::<SharedStringsTestInternalizeSharedWithoutSharedStringTableTest>::new_shared_strings_test_internalize_shared_without_shared_string_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
    pub shared_string: *mut DirectHandle<String>,
    pub main_isolate: *mut *mut isolate::Isolate,
    pub main_factory: *mut *mut Factory,
    /// Internalize shared string on the main isolate.
    pub main_internalized: *mut DirectHandle<String>,
}

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Create a new shared string on the main isolate.
        let string_length: i32 = 14;
        let internalize = false;
        *(*this).shared_string =
            create_shared_one_byte_string(*(*this).main_isolate, *(*this).main_factory, string_length, internalize)
                .first;
        check!(String::is_shared((*(*this).shared_string).arrow().arrow().arrow()), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space((*(*this).shared_string).deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Internalize shared string on the main isolate.
        *(*this).main_internalized =
            Factory::internalize_string_direct_handle_string(*(*this).main_factory, *(*this).shared_string);
        // Internalized string is not shared.
        check!(
            !String::is_shared((*(*this).main_internalized).arrow().arrow().arrow()),
            c"!main_internalized->IsShared()"
        );
        check!(
            !HeapLayout::in_any_shared_space((*(*this).main_internalized).deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        // Shared string is still shared.
        check!(String::is_shared((*(*this).shared_string).arrow().arrow().arrow()), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space((*(*this).shared_string).deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check_shared_string_is_equal_copy(*(*this).shared_string, *(*this).main_internalized);
        // Both have the same, valid hash.
        check!(
            Name::is_hash_field_computed(Name::raw_hash_field(
                (*(*this).shared_string).arrow().arrow().arrow() as *const Name
            )),
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(Name::raw_hash_field(
                (*(*this).main_internalized).arrow().arrow().arrow() as *const Name
            )),
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        check_eq_2!(
            Name::hash((*(*this).shared_string).arrow().arrow().arrow() as *const Name),
            Name::hash((*(*this).main_internalized).arrow().arrow().arrow() as *const Name),
            c"shared_string->hash() == main_internalized->hash()"
        );
    }
}

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeSharedWithoutSharedStringTableTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest),
    pub delete: unsafe fn(*mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest),
    pub set_up: unsafe fn(*mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest),
    pub test_body: unsafe fn(*mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestInternalizeSharedWithoutSharedStringTableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestInternalizeSharedWithoutSharedStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestInternalizeSharedWithoutSharedStringTableTestVtable {
        destroy: SharedStringsTestInternalizeSharedWithoutSharedStringTableTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestInternalizeSharedWithoutSharedStringTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = isolate::Isolate::factory(main_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new string on the main isolate and internalize it.
        let string_length: i32 = 14;
        let internalize = true;
        let PairStringDirectHandleString { first: shared_string, second: maybe_internalized_string } =
            create_shared_one_byte_string(main_isolate, main_factory, string_length, internalize);
        let main_pre_internalized = maybe_internalized_string.to_handle_checked();
        check!(String::is_shared(shared_string.arrow().arrow().arrow()), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check!(
            !String::is_shared(main_pre_internalized.arrow().arrow().arrow()),
            c"!main_pre_internalized->IsShared()"
        );
        check!(
            !HeapLayout::in_any_shared_space(main_pre_internalized.deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_pre_internalized)"
        );
        // Internalize shared string on the main isolate.
        let main_internalized = Factory::internalize_string_direct_handle_string(main_factory, shared_string);
        // Internalized string is not shared and equal to |main_pre_internalized|
        check!(!String::is_shared(main_internalized.arrow().arrow().arrow()), c"!main_internalized->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(main_internalized.deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        let _cmp =
            cmp_eq_impl_tagged_tagged_2::<String, String>(main_internalized.deref(), main_pre_internalized.deref());
        rt::check!(_cmp, v8_fatal, c"*main_internalized == *main_pre_internalized");
        // Shared string is still a sequential one-byte string.
        let _cmp = cmp_eq_impl(
            Map::instance_type(HeapObject::map(shared_string.arrow().arrow().arrow() as *const HeapObject).arrow()),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"shared_string->map()->instance_type() == InstanceType::SHARED_SEQ_ONE_BYTE_STRING_TYPE"
        );
        // Shared string is still shared.
        check!(String::is_shared(shared_string.arrow().arrow().arrow()), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check_shared_string_is_equal_copy(shared_string, main_internalized);
        // All strings have the same, valid hash.
        check!(
            Name::is_hash_field_computed(Name::raw_hash_field(shared_string.arrow().arrow().arrow() as *const Name)),
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(
                Name::raw_hash_field(main_internalized.arrow().arrow().arrow() as *const Name)
            ),
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(Name::raw_hash_field(
                main_pre_internalized.arrow().arrow().arrow() as *const Name
            )),
            c"String::IsHashFieldComputed(main_pre_internalized->raw_hash_field())"
        );
        check_eq_2!(
            Name::hash(shared_string.arrow().arrow().arrow() as *const Name),
            Name::hash(main_internalized.arrow().arrow().arrow() as *const Name),
            c"shared_string->hash() == main_internalized->hash()"
        );
        check_eq_2!(
            Name::hash(main_internalized.arrow().arrow().arrow() as *const Name),
            Name::hash(main_pre_internalized.arrow().arrow().arrow() as *const Name),
            c"main_internalized->hash() == main_pre_internalized->hash()"
        );
    }
}

pub static SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_lookup_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestLookupSharedWithoutSharedStringTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LookupSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1175,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1175,
            ),
            UniquePtrSharedStringsTestLookupSharedWithoutSharedStringTableTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SharedStringsTestLookupSharedWithoutSharedStringTableTest>,
                >(TestFactoryImplVtable::<
                    SharedStringsTestLookupSharedWithoutSharedStringTableTest,
                >::new_shared_strings_test_lookup_shared_without_shared_string_table_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestLookupSharedWithoutSharedStringTableTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest),
    pub delete: unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest),
    pub set_up: unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest),
    pub test_body: unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest),
    pub setup:
        unsafe fn(*mut SharedStringsTestLookupSharedWithoutSharedStringTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestLookupSharedWithoutSharedStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestLookupSharedWithoutSharedStringTableTestVtable {
        destroy: SharedStringsTestLookupSharedWithoutSharedStringTableTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestLookupSharedWithoutSharedStringTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestLookupSharedWithoutSharedStringTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

impl SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        if FlagValues::SINGLE_GENERATION.to_bool() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).shared_strings, true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = MultiClientIsolateTest::i_main_isolate(&raw const test);
        let main_factory = isolate::Isolate::factory(main_isolate);
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new shared string on the main isolate.
        let string = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            main_factory as *mut FactoryBase<Factory>,
            SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p()
                as *const i8,
            AllocationType::Old,
        ));
        let shared_string = String::share_direct_handle(main_isolate, string);
        check!(!String::is_shared(string.arrow().arrow().arrow()), c"!string->IsShared()");
        check!(!HeapLayout::in_any_shared_space(string.deref().base), c"!HeapLayout::InAnySharedSpace(*string)");
        check!(String::is_shared(shared_string.arrow().arrow().arrow()), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Original string can be externalized.
        check!(
            String::supports_externalization(string.arrow().arrow().arrow(), StringEncoding::ONE_BYTE_ENCODING),
            c"string->SupportsExternalization(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        // Shared string can't be externalized.
        check!(
            !String::supports_externalization(shared_string.arrow().arrow().arrow(), StringEncoding::ONE_BYTE_ENCODING),
            c"!shared_string->SupportsExternalization( v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
    }
}

pub static SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_externalize_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSharedStringsTestExternalizeSharedWithoutSharedStringTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SharedStringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalizeSharedWithoutSharedStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1222,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".as_ptr(),
                1222,
            ),
            UniquePtrSharedStringsTestExternalizeSharedWithoutSharedStringTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SharedStringsTestExternalizeSharedWithoutSharedStringTableTest>>(TestFactoryImplVtable::<SharedStringsTestExternalizeSharedWithoutSharedStringTableTest>::new_shared_strings_test_externalize_shared_without_shared_string_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Create a new shared string on the main isolate.
pub static SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<
    [i8; 17],
> = rt::Const::new(rt::chars(b"foobarstringtest"));

impl SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SharedStringsTest::construct(this as *mut SharedStringsTest);
        *(this as *mut *const rt::Table) =
            &raw const SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringsTest::destroy(this as *mut SharedStringsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestExternalizeSharedWithoutSharedStringTableTestVtable {
    pub destroy: unsafe fn(*mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest),
    pub delete: unsafe fn(*mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest),
    pub set_up: unsafe fn(*mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest),
    pub tear_down: unsafe fn(*mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest),
    pub test_body: unsafe fn(*mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest),
    pub setup: unsafe fn(
        *mut SharedStringsTestExternalizeSharedWithoutSharedStringTableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<SharedStringsTestExternalizeSharedWithoutSharedStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedStringsTestExternalizeSharedWithoutSharedStringTableTestVtable {
        destroy: SharedStringsTestExternalizeSharedWithoutSharedStringTableTest::destroy,
        delete: |p0| unsafe {
            SharedStringsTestExternalizeSharedWithoutSharedStringTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SharedStringsTestExternalizeSharedWithoutSharedStringTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
