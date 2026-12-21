// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/strings/shared-strings-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_primitive;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_persistent_handle::{Global, Persistent};
use crate::include::v8_platform::{Task, TaskVtable};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
    StringEncoding,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrSharedStringsTestConservativePinningScopeInClientIsolateTest,
    UniquePtrSharedStringsTestExternalizeSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestInternalizeSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestInternalizeWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestLookupSharedWithoutSharedStringTableTest,
    UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest,
    UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest,
    UniquePtrSharedStringsTestRegress1424955Test,
    UniquePtrSharedStringsTestSharedObjectRetainedByClientRememberedSetTest,
    UniquePtrSharedStringsTestSharedStringInClientGlobalHandleTest,
    UniquePtrSharedStringsTestSharedStringInGlobalHandleTest, UniquePtrSharedStringsTestStringShareTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorFixedArrayHandle, vector};
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_3, check_eq, check_gt, check_implies, check_not_null, cmp_eq_impl_tagged_tagged, v8_fatal,
};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of};
use crate::src::base::vector::{Vector, one_byte_vector, vector_of_with_size};
use crate::src::common::globals::{AllocationHint, AllocationType, GarbageCollectionReason, GarbageCollector};
use crate::src::copies::base::logging::cmp_ne_impl_string;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagList, FlagValues, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::gc_tracer::GCTracerMarkingType;
use crate::src::heap::heap::{
    CompleteSweepingReason, ConservativePinningScope, DisableConservativeStackScanningScopeForTesting, Heap,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, SafepointScope};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::pump_message_loop;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{
    HeapObject, is_cons_string, is_external_string_heap_object, is_internalized_string_heap_object,
    is_sliced_string_heap_object,
};
use crate::src::objects::name::Name;
use crate::src::objects::string::{String, StringShape};
use crate::src::objects::tagged::TaggedObject;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::tasks::cancelable_task::CancelableTask;
use crate::src::utils::allocation::{delete_array, str_dup};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::make_unique_wakeup_task;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_141_VALUE, SOURCE_LOCATION_IMPL_146_VALUE, SOURCE_LOCATION_IMPL_148_VALUE,
    SOURCE_LOCATION_IMPL_174_VALUE, SOURCE_LOCATION_IMPL_235_VALUE, SOURCE_LOCATION_IMPL_297_VALUE,
    SOURCE_LOCATION_IMPL_48_VALUE, SOURCE_LOCATION_IMPL_587_VALUE, SOURCE_LOCATION_IMPL_66_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_shared_strings_test;
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, ManualEvacuationCandidatesSelectionScope, ManualGCScope, force_evacuation_candidate,
    invoke_major_gc, invoke_minor_gc,
};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// In multi-cage mode we create one cage per isolate
// and we don't share objects between cages.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTest {
    pub base: TestWithPlatform,
    pub save_flags: SaveFlags,
}

rt::derives!(SharedStringsTest, base: TestWithPlatform);

impl SharedStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SHARED_STRINGS_TEST_VTABLE));
        self.save_flags.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SHARED_STRINGS_TEST_VTABLE));
        self.save_flags.destroy();
        TestWithPlatform::destroy(self);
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
        type_info: ptr::null(),
        slots: SharedStringsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

/// Some tests in this file allocate two Isolates in the same thread to directly
/// test shared string behavior. Because both are considered running, when
/// disposing these Isolates, one must be parked to not cause a deadlock in the
/// shared heap verification that happens on client Isolate disposal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateParkOnDisposeWrapper {
    pub isolate: Ptr<Isolate>,
    pub isolate_to_park: Ptr<Isolate>,
}

impl IsolateParkOnDisposeWrapper {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, isolate_to_park: Ptr<Isolate>) -> Self {
        Self { isolate, isolate_to_park }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let main_isolate = self.isolate_to_park.cast::<isolate::Isolate>().main_thread_local_isolate();
        main_isolate.execute_main_thread_while_parked(IsolateParkOnDisposeWrapperClosure { this_: self.p() });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateParkOnDisposeWrapperClosure {
    pub this_: Ptr<IsolateParkOnDisposeWrapper>,
}

impl IsolateParkOnDisposeWrapperClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.isolate.dispose(); }
}

impl rt::Destroy for IsolateParkOnDisposeWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateParkOnDisposeWrapper) { IsolateParkOnDisposeWrapper::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultiClientIsolateTest {
    pub main_isolate: Ptr<Isolate>,
    pub main_isolate_wakeup_counter: i32,
}

impl MultiClientIsolateTest {
    #[inline]
    pub unsafe fn new() -> Self {
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        let this = Self { main_isolate: Isolate::make(create_params), main_isolate_wakeup_counter: 0 };
        this.i_main_isolate().enter();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.i_main_isolate().exit();
        self.main_isolate.dispose();
    }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.main_isolate }

    #[inline]
    pub unsafe fn i_main_isolate(&self) -> Ptr<isolate::Isolate> { self.main_isolate.cast() }

    #[inline]
    pub unsafe fn main_isolate_wakeup_counter(&self) -> Ptr<i32> { self.main_isolate_wakeup_counter.p() }

    #[inline]
    pub unsafe fn new_client_isolate(&self) -> Ptr<Isolate> {
        check_not_null!(self.main_isolate, c"(main_isolate_) != nullptr");
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = allocator.get();
        Isolate::make(create_params)
    }
}

impl rt::Destroy for MultiClientIsolateTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultiClientIsolateTest) { MultiClientIsolateTest::destroy(&*this) }
}

pub unsafe fn collect_shared_garbage(heap: Ptr<Heap>) {
    heap.collect_garbage_shared(heap.main_thread_local_heap(), GarbageCollectionReason::Testing);
}

pub unsafe fn create_shared_one_byte_string(
    isolate: Ptr<isolate::Isolate>,
    factory: Ptr<Factory>,
    length: i32,
    internalize: bool,
) -> pair<DirectHandle<String>, MaybeDirectHandle<String>> {
    let ascii = rt::operator_new_array(rt::array_size::<i8>(length.wrapping_add(1) as usize, 0)).cast::<i8>();
    // Don't make single character strings, which will end up deduplicating to
    // an RO string and mess up the string table hit test.
    check_gt!(length, 1, c"length > 1");
    for j in 0..length {
        *ascii.offset(j as isize).m() = b'a' as i8;
    }
    *ascii.offset(length as isize).m() = 0;
    let mut internalized = MaybeHandle::<String>::new();
    if internalize {
        // When testing concurrent string table hits, pre-internalize a string
        // of the same contents so all subsequent internalizations are hits.
        internalized = MaybeHandle::<String>::from_handle(
            factory.internalize_string_string(factory.new_string_from_ascii_checked(ascii, AllocationType::Young)),
        );
        check!(
            is_internalized_string_heap_object(internalized.to_handle_checked().deref().base),
            c"IsInternalizedString(*internalized.ToHandleChecked())"
        );
    }
    let string = String::share_handle(isolate, factory.new_string_from_ascii_checked(ascii, AllocationType::Old));
    if !ascii.is_null() {
        rt::operator_delete_array(ascii.cast::<rt::c_void>());
    }
    check!(string.is_shared(), c"string->IsShared()");
    string.ensure_hash();
    pair::from_pair_3::<_, _, String>(make_pair::<
        Ptr<Handle_2<String>>,
        Ptr<MaybeHandle<String>>,
        _,
        _,
        Handle_2<String>,
        MaybeHandle<String>,
    >(string, internalized))
}

pub unsafe fn check_shared_string_is_equal_copy(shared: DirectHandle<String>, original: DirectHandle<String>) {
    check!(shared.is_shared(), c"shared->IsShared()");
    check!(shared.arrow().arrow().arrow().equals(original.deref()), c"shared->Equals(*original)");
    let _cmp = cmp_ne_impl_string(shared.deref(), original.deref());
    rt::check!(_cmp, v8_fatal, c"*shared != *original");
}

pub unsafe fn share_and_verify(isolate: Ptr<isolate::Isolate>, string: Handle_2<String>) -> Handle_2<String> {
    let shared = String::share_handle(isolate, string);
    check!(shared.is_shared(), c"shared->IsShared()");
    shared
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
}

rt::derives!(OneByteResource, base: ExternalOneByteStringResource);

impl OneByteResource {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OneByteResourceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn new(data: Ptr<i8>, length: usize) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length };
        this.vptr = Ptr::new(rt::table!(ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn dispose(&self) {
        check!(!self.is_disposed(), c"!IsDisposed()");
        delete_array(self.data);
        self.m().data = Ptr::null();
    }

    #[inline]
    pub unsafe fn is_disposed(&self) -> bool { self.data.is_null() }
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
    type_info: ptr::null(),
    slots: OneByteResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { (*p0).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const i8 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TwoByteResource {
    pub base: ExternalStringResource,
    pub data: Ptr<u16>,
    pub length: usize,
}

rt::derives!(TwoByteResource, base: ExternalStringResource);

impl TwoByteResource {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TwoByteResourceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalStringResource::destroy(self); }

    #[inline]
    pub unsafe fn new(data: Ptr<u16>, length: usize) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length };
        this.vptr = Ptr::new(rt::table!(TWO_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn dispose(&self) {
        delete_array(self.data);
        self.m().data = Ptr::null();
    }

    #[inline]
    pub unsafe fn is_disposed(&self) -> bool { self.data.is_null() }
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
    type_info: ptr::null(),
    slots: TwoByteResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { (*p0).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalResourceFactory {
    pub one_byte_resources: vector<Ptr<OneByteResource>, allocator<Ptr<OneByteResource>>>,
    pub two_byte_resources: vector<Ptr<TwoByteResource>, allocator<Ptr<TwoByteResource>>>,
}

impl ExternalResourceFactory {
    #[inline]
    pub unsafe fn new() -> Self { Self { one_byte_resources: vector::new(), two_byte_resources: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        for res in rt::values(self.one_byte_resources.begin_mut().__i, self.one_byte_resources.end_mut().__i) {
            check!(res.is_disposed(), c"res->IsDisposed()");
            if !res.is_null() {
                res.delete();
            }
        }
        for res in rt::values(self.two_byte_resources.begin_mut().__i, self.two_byte_resources.end_mut().__i) {
            check!(res.is_disposed(), c"res->IsDisposed()");
            if !res.is_null() {
                res.delete();
            }
        }
        self.two_byte_resources.destroy();
        self.one_byte_resources.destroy();
    }

    #[inline]
    pub unsafe fn create_one_byte_usize(&self, data: Ptr<i8>, length: usize, copy: bool) -> Ptr<OneByteResource> {
        let res = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()).cast::<OneByteResource>(),
            OneByteResource::new(if copy { str_dup(data) } else { data }, length),
        );
        self.register(res);
        res
    }

    #[inline]
    pub unsafe fn create_one_byte(&self, data: Ptr<i8>, copy: bool) -> Ptr<OneByteResource> {
        self.create_one_byte_usize(data, rt::strlen(data), copy)
    }

    #[inline]
    pub unsafe fn create_two_byte(&self, data: Ptr<u16>, length: usize) -> Ptr<TwoByteResource> {
        let res = rt::new_at(
            rt::operator_new(size_of::<TwoByteResource>()).cast::<TwoByteResource>(),
            TwoByteResource::new(data, length),
        );
        self.register_two_byte_resource(res);
        res
    }

    #[inline]
    pub unsafe fn create_two_byte_vector(&self, mut vector: Vector<u16>, copy: bool) -> Ptr<TwoByteResource> {
        if copy {
            rt::object!(UniqueArray<u16>, t = unique_copy_of::<Vector<u16>, u16, Vector<u16>>(vector));
            rt::scoped!(UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>, t_2 = t.release_data());
            vector = vector_of_with_size(t_2.release(), vector.size());
        }
        self.create_two_byte(vector.data(), vector.size())
    }

    #[inline]
    pub unsafe fn register(&self, res: Ptr<OneByteResource>) { self.one_byte_resources.push_back_copy(res); }

    #[inline]
    pub unsafe fn register_two_byte_resource(&self, res: Ptr<TwoByteResource>) {
        self.two_byte_resources.push_back_copy(res);
    }
}

impl rt::Destroy for ExternalResourceFactory {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalResourceFactory) { ExternalResourceFactory::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestStringShareTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestStringShareTest, base: SharedStringsTest);

impl SharedStringsTestStringShareTest {
    pub unsafe fn test_body(&self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        rt::scoped!(ExternalResourceFactory, resource_factory = ExternalResourceFactory::new());
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = test.i_main_isolate();
        let factory = i_isolate.factory();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // A longer string so that concatenated to itself, the result is >
        // ConsString::MIN_LENGTH.
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = Vector::<u16>::with_data(raw_two_byte.p().cast(), 3);
        // Strings are flattened then copied if the flatten didn't already create a
        // new copy.

        // Old strings.
        let one_byte_seq = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Old);
        let two_byte_seq =
            factory.new_string_from_two_byte(two_byte.to_vector(), AllocationType::Old).to_handle_checked();
        check!(!one_byte_seq.is_shared(), c"!one_byte_seq->IsShared()");
        check!(!two_byte_seq.is_shared(), c"!two_byte_seq->IsShared()");
        let shared_one_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, one_byte_seq));
        let shared_two_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, two_byte_seq));
        check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::from_handle(one_byte_seq));
        check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::from_handle(two_byte_seq));
        // Internalized strings.
        let one_byte_seq = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Old);
        let two_byte_seq =
            factory.new_string_from_two_byte(two_byte.to_vector(), AllocationType::Old).to_handle_checked();
        check!(!one_byte_seq.is_shared(), c"!one_byte_seq->IsShared()");
        check!(!two_byte_seq.is_shared(), c"!two_byte_seq->IsShared()");
        let one_byte_intern = factory.internalize_string_string(one_byte_seq);
        let two_byte_intern = factory.internalize_string_string(two_byte_seq);
        check!(!one_byte_intern.is_shared(), c"!one_byte_intern->IsShared()");
        check!(!two_byte_intern.is_shared(), c"!two_byte_intern->IsShared()");
        let shared_one_byte_intern = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, one_byte_intern));
        let shared_two_byte_intern = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, two_byte_intern));
        check_shared_string_is_equal_copy(shared_one_byte_intern, DirectHandle::from_handle(one_byte_intern));
        check_shared_string_is_equal_copy(shared_two_byte_intern, DirectHandle::from_handle(two_byte_intern));
        // External strings.
        let one_byte_ext = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Old);
        let two_byte_ext =
            factory.new_string_from_two_byte(two_byte.to_vector(), AllocationType::Old).to_handle_checked();
        let one_byte_res = resource_factory.create_one_byte(RAW_ONE_BYTE.p().cast(), true);
        let two_byte_res = resource_factory.create_two_byte_vector(two_byte, true);
        check!(
            String::make_external_external_one_byte_string_resource(
                i_isolate,
                DirectHandle::from_handle(one_byte_ext),
                one_byte_res.cast()
            ),
            c"String::MakeExternal(i_isolate, one_byte_ext, one_byte_res)"
        );
        check!(
            String::make_external(i_isolate, DirectHandle::from_handle(two_byte_ext), two_byte_res.cast()),
            c"String::MakeExternal(i_isolate, two_byte_ext, two_byte_res)"
        );
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
            i_isolate
                .heap_mut()
                .collect_garbage_shared(i_isolate.main_thread_local_heap(), GarbageCollectionReason::Testing);
        }
        check!(is_external_string_heap_object(one_byte_ext.deref().base), c"IsExternalString(*one_byte_ext)");
        check!(is_external_string_heap_object(two_byte_ext.deref().base), c"IsExternalString(*two_byte_ext)");
        check!(!one_byte_ext.is_shared(), c"!one_byte_ext->IsShared()");
        check!(!two_byte_ext.is_shared(), c"!two_byte_ext->IsShared()");
        let shared_one_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, one_byte_ext));
        let shared_two_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, two_byte_ext));
        check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::from_handle(one_byte_ext));
        check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::from_handle(two_byte_ext));
        if !FlagValues::SINGLE_GENERATION.to_value() {
            // Young strings
            let young_one_byte_seq =
                factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
            let young_two_byte_seq =
                factory.new_string_from_two_byte(two_byte.to_vector(), AllocationType::Young).to_handle_checked();
            check!(
                HeapLayout::in_young_generation_heap_object(young_one_byte_seq.deref().base),
                c"HeapLayout::InYoungGeneration(*young_one_byte_seq)"
            );
            check!(
                HeapLayout::in_young_generation_heap_object(young_two_byte_seq.deref().base),
                c"HeapLayout::InYoungGeneration(*young_two_byte_seq)"
            );
            check!(!young_one_byte_seq.is_shared(), c"!young_one_byte_seq->IsShared()");
            check!(!young_two_byte_seq.is_shared(), c"!young_two_byte_seq->IsShared()");
            let shared_one_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, young_one_byte_seq));
            let shared_two_byte = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, young_two_byte_seq));
            check_shared_string_is_equal_copy(shared_one_byte, DirectHandle::from_handle(young_one_byte_seq));
            check_shared_string_is_equal_copy(shared_two_byte, DirectHandle::from_handle(young_two_byte_seq));
        }
        if !FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
            // Thin strings
            let one_byte_seq1 = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
            let one_byte_seq2 = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
            check!(!one_byte_seq1.is_shared(), c"!one_byte_seq1->IsShared()");
            check!(!one_byte_seq2.is_shared(), c"!one_byte_seq2->IsShared()");
            factory.internalize_string_string(one_byte_seq1);
            factory.internalize_string_string(one_byte_seq2);
            check!(StringShape::new(one_byte_seq2.deref()).is_thin(), c"StringShape(*one_byte_seq2).IsThin()");
            let shared = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, one_byte_seq2));
            check_shared_string_is_equal_copy(shared, DirectHandle::from_handle(one_byte_seq2));
        }
        // Cons strings
        let one_byte_seq1 = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
        let one_byte_seq2 = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
        check!(!one_byte_seq1.is_shared(), c"!one_byte_seq1->IsShared()");
        check!(!one_byte_seq2.is_shared(), c"!one_byte_seq2->IsShared()");
        let cons = factory
            .new_cons_string_left_handle(one_byte_seq1, one_byte_seq2, AllocationType::Young)
            .to_handle_checked();
        check!(!cons.is_shared(), c"!cons->IsShared()");
        check!(is_cons_string(cons.deref().base), c"IsConsString(*cons)");
        let shared = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, cons));
        check_shared_string_is_equal_copy(shared, DirectHandle::from_handle(cons));
        // Sliced strings
        let one_byte_seq = factory.new_string_from_ascii_checked(RAW_ONE_BYTE.p().cast(), AllocationType::Young);
        check!(!one_byte_seq.is_shared(), c"!one_byte_seq->IsShared()");
        let sliced = factory.new_sub_string_handle(one_byte_seq, 1, one_byte_seq.length());
        check!(!sliced.is_shared(), c"!sliced->IsShared()");
        check!(is_sliced_string_heap_object(sliced.deref().base), c"IsSlicedString(*sliced)");
        let shared = <DirectHandle<String>>::from_handle(share_and_verify(i_isolate, sliced));
        check_shared_string_is_equal_copy(shared, DirectHandle::from_handle(sliced));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StringShare".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    235,
                ))
                .0,
            ),
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                235,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                235,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestStringShareTest>(
                    TestFactoryImpl::<SharedStringsTestStringShareTest>::new_shared_strings_test_string_share_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

/// A longer string so that concatenated to itself, the result is >
/// ConsString::MIN_LENGTH.
pub static RAW_ONE_BYTE: rt::Const<[i8; 56]> =
    rt::Const::new(rt::chars(b"Lorem ipsum dolor sit amet, consectetur adipiscing elit"));

impl SharedStringsTestStringShareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_STRINGS_TEST_STRING_SHARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestStringShareTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInGlobalHandleTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestSharedStringInGlobalHandleTest, base: SharedStringsTest);

impl SharedStringsTestSharedStringInGlobalHandleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = test.i_main_isolate();
        let factory = i_isolate.factory();
        let _handle_scope = rt::scoped(HandleScope::new(i_isolate));
        let shared_string = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foobar".p(), AllocationType::SharedOld),
        );
        check!(
            HeapLayout::in_writable_shared_space(shared_string.deref().base),
            c"HeapLayout::InWritableSharedSpace(*shared_string)"
        );
        let lh_shared_string = Utils::to_local_string(shared_string);
        rt::scoped!(
            Global<v8_primitive::String>,
            gh_shared_string = Global::with_isolate(test.main_isolate(), lh_shared_string)
        );
        gh_shared_string.set_weak();
        invoke_major_gc(i_isolate);
        check!(!gh_shared_string.is_empty(), c"!gh_shared_string.IsEmpty()");
    }
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_string_in_global_handle_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedStringInGlobalHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 388)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 388), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 388), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestSharedStringInGlobalHandleTest>(TestFactoryImpl::<SharedStringsTestSharedStringInGlobalHandleTest>::new_shared_strings_test_shared_string_in_global_handle_test())).0).release().cast())
    };
}

impl SharedStringsTestSharedStringInGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_SHARED_STRING_IN_GLOBAL_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestSharedStringInGlobalHandleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WakeupTask {
    pub base: CancelableTask,
    pub wakeup_counter: Ptr<i32>,
}

rt::derives!(WakeupTask, base: CancelableTask);

impl WakeupTask {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WakeupTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { CancelableTask::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>, wakeup_counter: Ptr<i32>) {
        CancelableTask::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(WAKEUP_TASK_VTABLE));
        self.m().base_task.vptr = Ptr::new(rt::table!(WAKEUP_TASK_VTABLE, 1));
        self.m().wakeup_counter = wakeup_counter;
    }

    /// v8::internal::CancelableTask overrides.
    #[inline]
    pub unsafe fn run_internal(&self) { *self.wakeup_counter.m() = (*self.wakeup_counter).wrapping_add(1); }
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
        type_info: ptr::null(),
        slots: WakeupTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { Ptr::new(p0 as *mut CancelableTask).run() },
            run_internal: |p0| unsafe { (*p0).run_internal() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WakeupTask, base.base_task) as isize),
        type_info: ptr::null(),
        slots: TaskVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)).cast::<WakeupTask>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)).cast::<WakeupTask>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8).sub(offset_of!(WakeupTask, base.base_task)).cast::<rt::c_void>(),
                );
            },
            run: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(CancelableTask, base_task)).cast::<CancelableTask>().run()
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerIsolateThread {
    pub base: Thread,
    pub test: Ptr<MultiClientIsolateTest>,
}

rt::derives!(WorkerIsolateThread, base: Thread);

impl WorkerIsolateThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<i8>, test: Ptr<MultiClientIsolateTest>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(WORKER_ISOLATE_THREAD_VTABLE));
        self.m().test = test;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let client = self.test.new_client_isolate();
        let i_client = client.cast::<isolate::Isolate>();
        let factory = i_client.factory();
        rt::scoped!(Global<v8_primitive::String>, gh_shared_string = Global::<v8_primitive::String>::new());
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            {
                let _handle_scope = rt::scoped(HandleScope::new(i_client));
                let shared_string = <DirectHandle<String>>::from_handle(
                    factory.new_string_from_ascii_checked(c"foobar".p(), AllocationType::SharedOld),
                );
                check!(
                    HeapLayout::in_writable_shared_space(shared_string.deref().base),
                    c"HeapLayout::InWritableSharedSpace(*shared_string)"
                );
                let lh_shared_string = Utils::to_local_string(shared_string);
                gh_shared_string.reset_with_isolate(self.test.main_isolate(), lh_shared_string.p());
                gh_shared_string.set_weak();
            }
            // We need to invoke GC without stack, otherwise some objects may
            // survive.
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(i_client.heap_mut())
            );
            i_client
                .heap_mut()
                .collect_garbage_shared(i_client.main_thread_local_heap(), GarbageCollectionReason::Testing);
        }
        check!(gh_shared_string.is_empty(), c"gh_shared_string.IsEmpty()");
        client.dispose();
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(
                    self.test.i_main_isolate(),
                    self.test.main_isolate_wakeup_counter(),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_297_VALUE.p() }),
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
    unsafe fn destroy(this: *mut WorkerIsolateThread) { WorkerIsolateThread::destroy(&*this) }
}

pub static WORKER_ISOLATE_THREAD_VTABLE: rt::Const<(rt::VTable<WorkerIsolateThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WorkerIsolateThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedStringInClientGlobalHandleTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestSharedStringInClientGlobalHandleTest, base: SharedStringsTest);

impl SharedStringsTestSharedStringInClientGlobalHandleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(manual_gc_scope = ManualGCScope::construct(test.i_main_isolate()));
        rt::object!(thread = WorkerIsolateThread::construct(c"worker".p(), test.p()));
        check!(thread.start(), c"thread.Start()");
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_string_in_client_global_handle_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedStringInClientGlobalHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 471)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 471), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 471), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestSharedStringInClientGlobalHandleTest>(TestFactoryImpl::<SharedStringsTestSharedStringInClientGlobalHandleTest>::new_shared_strings_test_shared_string_in_client_global_handle_test())).0).release().cast())
    };
}

impl SharedStringsTestSharedStringInClientGlobalHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_SHARED_STRING_IN_CLIENT_GLOBAL_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestSharedStringInClientGlobalHandleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForPagePromotions {
    pub base: Thread,
    pub test: Ptr<MultiClientIsolateTest>,
    pub shared_string: Ptr<Handle_2<String>>,
}

rt::derives!(ClientIsolateThreadForPagePromotions, base: Thread);

impl ClientIsolateThreadForPagePromotions {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        test: Ptr<MultiClientIsolateTest>,
        shared_string: Ptr<Handle_2<String>>,
        witness: Ptr<ManualGCScope>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(CLIENT_ISOLATE_THREAD_FOR_PAGE_PROMOTIONS_VTABLE));
        self.m().test = test;
        self.m().shared_string = shared_string;
    }

    #[inline]
    pub unsafe fn run(&self) {
        check_3!(V8_FLAGS.minor_ms, c"v8_flags.minor_ms");
        let client = self.test.new_client_isolate();
        let i_client = client.cast::<isolate::Isolate>();
        let factory = i_client.factory();
        let heap = i_client.heap_mut();
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(client));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            let young_object = <DirectHandle<FixedArray>>::from_handle(factory.new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            check!(
                HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address = HeapObject::address(&young_object);
            rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            self.p().cast::<HeapInternalsBase>().fill_current_page(heap.new_space(), handles.p());
            check!(!heap.contains((*self.shared_string).deref().base), c"!heap->Contains(**shared_string_)");
            check!(
                heap.shared_heap_contains((*self.shared_string).deref().base),
                c"heap->SharedHeapContains(**shared_string_)"
            );
            young_object.set_value(
                0,
                TaggedObject::from_tagged_impl((*self.shared_string).deref().base.base),
                DEFAULT_MODE,
            );
            invoke_major_gc(i_client);
            heap.complete_sweeping_full(CompleteSweepingReason::Testing);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            check!(
                !HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            check!(heap.contains(young_object.deref().base), c"heap->Contains(*young_object)");
            check_eq!(
                young_object_address,
                HeapObject::address(&young_object),
                c"young_object_address == young_object->address()"
            );
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = young_object.raw_field_of_first_element();
            check!(RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::contains(MutablePage::from_heap_object(i_client, young_object.deref().base), slot.address()), c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        client.dispose();
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(
                    self.test.i_main_isolate(),
                    self.test.main_isolate_wakeup_counter(),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() }),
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
        ClientIsolateThreadForPagePromotions::destroy(&*this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_PAGE_PROMOTIONS_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForPagePromotionsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ClientIsolateThreadForPagePromotionsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest, base: SharedStringsTest);

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if !V8_FLAGS.minor_ms.to_value() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = test.i_main_isolate();
        let shared_isolate = i_isolate.shared_space_isolate();
        let shared_heap = shared_isolate.heap_mut();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = i_isolate
            .factory()
            .new_string_from_ascii_checked(TEST_BODY_RAW_ONE_BYTE.p().cast(), AllocationType::SharedOld);
        check!(shared_heap.contains(shared_string.deref().base), c"shared_heap->Contains(*shared_string)");
        rt::object!(
            thread = ClientIsolateThreadForPagePromotions::construct(
                c"worker".p(),
                test.p(),
                shared_string.p(),
                manual_gc_scope
            )
        );
        check!(thread.start(), c"thread.Start()");
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_test_test_info() {
    *SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterOldToSharedForPromotedPageFromClient".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 557)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 557), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 557), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest>(TestFactoryImpl::<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest>::new_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_test())).0).release().cast())
    };
}

pub static TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest, base: SharedStringsTest);

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if !V8_FLAGS.minor_ms.to_value() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        // Prevent the incremental GC from finishing and finalizing in a
        // task.
        rt::object!(
            no_incremental_marking_task =
                FlagScope::<bool>::construct(V8_FLAGS.p().incremental_marking_task.p(), false)
        );
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let i_isolate = test.i_main_isolate();
        let shared_isolate = i_isolate.shared_space_isolate();
        let shared_heap = shared_isolate.heap_mut();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let mut shared_string = i_isolate.factory().new_string_from_ascii_checked(SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_BODY_RAW_ONE_BYTE.p().cast(), AllocationType::SharedOld);
        check!(shared_heap.contains(shared_string.deref().base), c"shared_heap->Contains(*shared_string)");
        // Start an incremental shared GC such that shared_string resides on an
        // evacuation candidate.
        force_evacuation_candidate(NormalPage::from_heap_object(shared_string.deref().base));
        let marking = shared_heap.incremental_marking();
        check!(marking.is_stopped(), c"marking->IsStopped()");
        {
            rt::object!(
                safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                    shared_isolate,
                    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
                )
            );
            shared_heap.tracer().start_cycle(
                GarbageCollector::MARK_COMPACTOR,
                GarbageCollectionReason::Testing,
                c"collector cctest".p(),
                GCTracerMarkingType::Incremental,
            );
            marking.start(GarbageCollector::MARK_COMPACTOR, GarbageCollectionReason::Testing, c"testing".p());
        }
        rt::object!(
            thread = ClientIsolateThreadForPagePromotions::construct(
                c"worker".p(),
                test.p(),
                shared_string.p(),
                manual_gc_scope
            )
        );
        check!(thread.start(), c"thread.Start()");
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_during_incremental_marking_test_test_info()
 {
    *SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 599)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 599), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 599), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest>(TestFactoryImpl::<SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest>::new_shared_strings_test_register_old_to_shared_for_promoted_page_from_client_during_incremental_marking_test())).0).release().cast())
    };
}

pub static SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_STRINGS_TEST_REGISTER_OLD_TO_SHARED_FOR_PROMOTED_PAGE_FROM_CLIENT_DURING_INCREMENTAL_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: SharedStringsTestRegisterOldToSharedForPromotedPageFromClientDuringIncrementalMarkingTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForRetainingByRememberedSet {
    pub base: Thread,
    pub test: Ptr<MultiClientIsolateTest>,
    pub weak_ref: Ptr<Persistent<v8_primitive::String>>,
    pub client_isolate: Ptr<Isolate>,
    pub wakeup_counter: i32,
}

rt::derives!(ClientIsolateThreadForRetainingByRememberedSet, base: Thread);

impl ClientIsolateThreadForRetainingByRememberedSet {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<i8>,
        test: Ptr<MultiClientIsolateTest>,
        weak_ref: Ptr<Persistent<v8_primitive::String>>,
        witness: Ptr<ManualGCScope>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(CLIENT_ISOLATE_THREAD_FOR_RETAINING_BY_REMEMBERED_SET_VTABLE));
        self.m().test = test;
        self.m().weak_ref = weak_ref;
        self.m().wakeup_counter = 0;
    }

    #[inline]
    pub unsafe fn run(&self) {
        check_3!(V8_FLAGS.minor_ms, c"v8_flags.minor_ms");
        self.m().client_isolate = self.test.new_client_isolate();
        let i_client = self.client_isolate.cast::<isolate::Isolate>();
        let factory = i_client.factory();
        let heap = i_client.heap_mut();
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.client_isolate));
            let _scope = rt::scoped(HandleScope::new(i_client));
            let young_object = factory.new_fixed_array(1, AllocationType::Young, AllocationHint::new());
            check!(
                HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"HeapLayout::InYoungGeneration(*young_object)"
            );
            let young_object_address = young_object.address();
            rt::scoped!(VectorFixedArrayHandle, handles = VectorFixedArrayHandle::new());
            // Make the whole page transition from new->old, getting the buffers
            // processed in the sweeper (relying on marking information) instead of
            // processing during newspace evacuation.
            self.p().cast::<HeapInternalsBase>().fill_current_page(heap.new_space(), handles.p());
            // Create a new to shared reference.
            check!(!self.weak_ref.is_empty(), c"!weak_ref_->IsEmpty()");
            let shared_string = Utils::open_handle(self.weak_ref.get(self.client_isolate));
            check!(!heap.contains(shared_string.deref().base), c"!heap->Contains(*shared_string)");
            check!(heap.shared_heap_contains(shared_string.deref().base), c"heap->SharedHeapContains(*shared_string)");
            young_object.set_value(0, TaggedObject::from_tagged_impl(shared_string.deref().base.base), DEFAULT_MODE);
            invoke_major_gc(i_client);
            // Object should get promoted using page promotion, so address should
            // remain the same.
            check!(
                !HeapLayout::in_young_generation_heap_object(young_object.deref().base),
                c"!HeapLayout::InYoungGeneration(*young_object)"
            );
            check!(heap.contains(young_object.deref().base), c"heap->Contains(*young_object)");
            check_eq!(young_object_address, young_object.address(), c"young_object_address == young_object->address()");
            // GC should still be in progress (unless heap verification is enabled).
            check_implies!(
                !FlagValues::VERIFY_HEAP.to_value(),
                heap.sweeping_in_progress(),
                c"!v8_flags.verify_heap implies heap->sweeping_in_progress()"
            );
            // Inform main thread that the client is set up and is doing a GC.
            rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                    &mut rt::scoped(make_unique_wakeup_task(
                        self.test.i_main_isolate(),
                        self.test.main_isolate_wakeup_counter(),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_587_VALUE.p() }),
            );
            // We need to ensure that the shared GC does not scan the stack for this
            // client, otherwise some objects may survive.
            rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
            // Wait for main thread to do a shared GC.
            while self.wakeup_counter < 1 {
                pump_message_loop(V8::get_current_platform(), self.isolate(), MessageLoopBehavior::WaitForWork);
            }
            // Since the GC promoted that string into shared heap, it also needs to
            // create an OLD_TO_SHARED slot.
            let slot = young_object.raw_field_of_first_element();
            check!(RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::contains(MutablePage::from_heap_object(i_client, young_object.deref().base), slot.address()), c"RememberedSet<OLD_TO_SHARED>::Contains( MutablePage::FromHeapObject(i_client, *young_object), slot.address())");
        }
        self.client_isolate.dispose();
        // Inform main thread that client is finished.
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(
                    self.test.i_main_isolate(),
                    self.test.main_isolate_wakeup_counter(),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_66_VALUE.p() }),
        );
    }

    #[inline]
    // DCHECK_NOT_NULL(client_isolate);
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.client_isolate }

    #[inline]
    pub unsafe fn wakeup_counter(&self) -> Ptr<i32> { self.wakeup_counter.p() }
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
        ClientIsolateThreadForRetainingByRememberedSet::destroy(&*this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_RETAINING_BY_REMEMBERED_SET_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForRetainingByRememberedSetVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ClientIsolateThreadForRetainingByRememberedSetVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestSharedObjectRetainedByClientRememberedSetTest, base: SharedStringsTest);

impl SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        if !V8_FLAGS.minor_ms.to_value() {
            return;
        }
        rt::object!(
            no_stress_concurrent_allocation =
                FlagScope::<bool>::construct(V8_FLAGS.p().stress_concurrent_allocation.p(), false)
        ); // For seal_current_objects.
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        let _manual_evacuation_candidate_selection_scope =
            rt::scoped(ManualEvacuationCandidatesSelectionScope::new(manual_gc_scope));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let isolate = test.main_isolate();
        let i_isolate = test.i_main_isolate();
        let shared_isolate = i_isolate.shared_space_isolate();
        let shared_heap = shared_isolate.heap_mut();
        // We need to invoke GC without stack, otherwise some objects may survive.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(shared_heap));
        // Create two weak references to Strings. One should die, the other should be
        // kept alive by the client isolate.
        rt::scoped!(Persistent<v8_primitive::String>, live_weak_ref = Persistent::<v8_primitive::String>::new());
        rt::scoped!(Persistent<v8_primitive::String>, dead_weak_ref = Persistent::<v8_primitive::String>::new());
        {
            let _scope = rt::scoped(HandleScope::new(i_isolate));
            let live_shared_string = <DirectHandle<String>>::from_handle(
                i_isolate.factory().new_string_from_ascii_checked(
                    SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE
                        .p()
                        .cast(),
                    AllocationType::SharedOld,
                ),
            );
            check!(
                shared_heap.contains(live_shared_string.deref().base),
                c"shared_heap->Contains(*live_shared_string)"
            );
            live_weak_ref.reset_with_isolate(isolate, Ptr::to(&mut Utils::to_local_string(live_shared_string)));
            live_weak_ref.set_weak();
            let dead_shared_string = <DirectHandle<String>>::from_handle(
                i_isolate.factory().new_string_from_ascii_checked(
                    SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE
                        .p()
                        .cast(),
                    AllocationType::SharedOld,
                ),
            );
            check!(
                shared_heap.contains(dead_shared_string.deref().base),
                c"shared_heap->Contains(*dead_shared_string)"
            );
            dead_weak_ref.reset_with_isolate(isolate, Ptr::to(&mut Utils::to_local_string(dead_shared_string)));
            dead_weak_ref.set_weak();
        }
        rt::object!(
            thread = ClientIsolateThreadForRetainingByRememberedSet::construct(
                c"worker".p(),
                test.p(),
                live_weak_ref.p(),
                manual_gc_scope
            )
        );
        check!(thread.start(), c"thread.Start()");
        // Wait for client isolate to allocate objects and start a GC.
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        // Do shared GC. The live weak ref should be kept alive via an OLD_TO_SHARED
        // slot in the client isolate.
        check!(!live_weak_ref.is_empty(), c"!live_weak_ref.IsEmpty()");
        check!(!dead_weak_ref.is_empty(), c"!dead_weak_ref.IsEmpty()");
        collect_shared_garbage(i_isolate.heap_mut());
        check!(!live_weak_ref.is_empty(), c"!live_weak_ref.IsEmpty()");
        check!(dead_weak_ref.is_empty(), c"dead_weak_ref.IsEmpty()");
        // Inform client that shared GC is finished.
        rt::scoped!(unique_ptr<WakeupTask, default_delete<WakeupTask>>, thread_wakeup_task = make_unique_wakeup_task(thread.isolate().cast(), thread.wakeup_counter()));
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(thread.isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(thread_wakeup_task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_174_VALUE.p() }),
        );
        while *test.main_isolate_wakeup_counter() < 2 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_shared_object_retained_by_client_remembered_set_test_test_info() {
    *SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"SharedObjectRetainedByClientRememberedSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 761)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 761), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 761), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestSharedObjectRetainedByClientRememberedSetTest>(TestFactoryImpl::<SharedStringsTestSharedObjectRetainedByClientRememberedSetTest>::new_shared_strings_test_shared_object_retained_by_client_remembered_set_test())).0).release().cast())
    };
}

pub static SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<
    [i8; 4],
> = rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestSharedObjectRetainedByClientRememberedSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_SHARED_OBJECT_RETAINED_BY_CLIENT_REMEMBERED_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestSharedObjectRetainedByClientRememberedSetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Regress1424955ClientIsolateThread {
    pub base: Thread,
    pub test: Ptr<MultiClientIsolateTest>,
    pub client_isolate: Ptr<Isolate>,
    pub wakeup_counter: i32,
}

rt::derives!(Regress1424955ClientIsolateThread, base: Thread);

impl Regress1424955ClientIsolateThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<i8>, test: Ptr<MultiClientIsolateTest>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(REGRESS1424955_CLIENT_ISOLATE_THREAD_VTABLE));
        self.m().test = test;
        self.m().wakeup_counter = 0;
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.m().client_isolate = self.test.new_client_isolate();
        let i_client = self.client_isolate.cast::<isolate::Isolate>();
        let i_client_heap = i_client.heap_mut();
        let factory = i_client.factory();
        {
            // Allocate an object so that there is work for the sweeper. Otherwise,
            // starting a minor GC after a full GC may finalize sweeping since it is
            // out of work.
            let _isolate_scope = rt::scoped(IsolateScope::new(self.client_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(i_client));
            factory.new_fixed_array(64, AllocationType::Old, AllocationHint::new());
            // Start sweeping.
            invoke_major_gc(i_client);
            check!(i_client_heap.sweeping_in_progress(), c"i_client_heap->sweeping_in_progress()");
            // Inform the initiator thread it's time to request a global safepoint.
            rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                    &mut rt::scoped(make_unique_wakeup_task(
                        self.test.i_main_isolate(),
                        self.test.main_isolate_wakeup_counter(),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
            );
            // Wait for the initiator thread to request a global safepoint.
            while !i_client.shared_space_isolate().global_safepoint().is_requested_for_testing() {
                OS::sleep(TimeDelta::from_milliseconds(1));
            }
            // Start a minor GC. This will cause this client isolate to join the
            // global safepoint. At which point, the initiator isolate will try to
            // finalize sweeping on behalf of this client isolate.
            invoke_minor_gc(i_client);
        }
        // Wait for the initiator isolate to finish the shared GC.
        while self.wakeup_counter < 1 {
            pump_message_loop(V8::get_current_platform(), self.client_isolate, MessageLoopBehavior::WaitForWork);
        }
        self.client_isolate.dispose();
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(
                    self.test.i_main_isolate(),
                    self.test.main_isolate_wakeup_counter(),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() }),
        );
    }

    #[inline]
    // DCHECK_NOT_NULL(client_isolate);
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.client_isolate }

    #[inline]
    pub unsafe fn wakeup_counter(&self) -> Ptr<i32> { self.wakeup_counter.p() }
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
    unsafe fn destroy(this: *mut Regress1424955ClientIsolateThread) {
        Regress1424955ClientIsolateThread::destroy(&*this)
    }
}

pub static REGRESS1424955_CLIENT_ISOLATE_THREAD_VTABLE: rt::Const<(
    rt::VTable<Regress1424955ClientIsolateThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: Regress1424955ClientIsolateThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

/// TOOD(pthier): This test doesn't belong here. It should be moved to
/// shared-heap testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestRegress1424955Test {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestRegress1424955Test, base: SharedStringsTest);

impl SharedStringsTestRegress1424955Test {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // When heap verification is enabled, sweeping is finalized in the atomic
        // pause. This issue requires that sweeping is still in progress after the
        // atomic pause is finished.
        if FlagValues::VERIFY_HEAP.to_value() {
            return;
        }
        rt::object!(shared_heap = FlagScope::<bool>::construct(V8_FLAGS.p().shared_heap.p(), true));
        FlagList::enforce_flag_implications();
        rt::object!(manual_gc_scope = ManualGCScope::construct(Ptr::null()));
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(thread = Regress1424955ClientIsolateThread::construct(c"worker".p(), test.p()));
        check!(thread.start(), c"thread.Start()");
        // Wait for client thread to start sweeping.
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        // Client isolate waits for this isolate to request a global safepoint and
        // then triggers a minor GC.
        collect_shared_garbage(test.i_main_isolate().heap_mut());
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(thread.isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(thread.isolate().cast(), thread.wakeup_counter())).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_146_VALUE.p() }),
        );
        // Wait for client isolate to finish the minor GC and dispose of its isolate.
        while *test.main_isolate_wakeup_counter() < 2 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_REGRESS1424955_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_regress1424955_test_test_info() {
    *SHARED_STRINGS_TEST_REGRESS1424955_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress1424955".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    919,
                ))
                .0,
            ),
            get_type_id_shared_strings_test(),
            SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                919,
            ),
            SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/shared-strings-unittest.cc".p(),
                919,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestRegress1424955Test>(
                    TestFactoryImpl::<SharedStringsTestRegress1424955Test>::new_shared_strings_test_regress1424955_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SharedStringsTestRegress1424955Test {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SHARED_STRINGS_TEST_REGRESS1424955_TEST_VTABLE));
        // TOOD(pthier): This test doesn't belong here. It should be moved to
        // shared-heap testing.
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestRegress1424955TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This client isolate thread and the following test are equivalent to
/// `HeapTest.ConservativePinningScopeMarkCompactRetainsObjectReachableFromStack`
/// in heap-unittest.cc but for client isolates and shared heap GCs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClientIsolateThreadForConservativePinningScope {
    pub base: Thread,
    pub test: Ptr<MultiClientIsolateTest>,
}

rt::derives!(ClientIsolateThreadForConservativePinningScope, base: Thread);

impl ClientIsolateThreadForConservativePinningScope {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    /// Expects a ManualGCScope to be in scope while `Run()` is executed.
    #[inline]
    pub unsafe fn construct(&self, name: Ptr<i8>, test: Ptr<MultiClientIsolateTest>, witness: Ptr<ManualGCScope>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(name, 0)));
        self.m().vptr = Ptr::new(rt::table!(CLIENT_ISOLATE_THREAD_FOR_CONSERVATIVE_PINNING_SCOPE_VTABLE));
        self.m().test = test;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let client = self.test.new_client_isolate();
        let i_client = client.cast::<isolate::Isolate>();
        let shared_isolate = i_client.shared_space_isolate();
        let shared_heap = shared_isolate.heap_mut();
        let factory = i_client.factory();
        let heap = i_client.heap_mut();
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
                let shared_string =
                    factory.new_string_from_ascii_checked(RUN_RAW_ONE_BYTE.p().cast(), AllocationType::SharedOld);
                check!(shared_heap.contains(shared_string.deref().base), c"shared_heap->Contains(*shared_string)");
                // Set a weak Global reference to `str` to check that it isn't
                // reclaimed. Scavenger should not strongify weak Globals.
                global.reset_with_isolate(
                    client,
                    Ptr::to(&mut Utils::to_local::<String, _, v8_primitive::String>(shared_string)),
                );
                global.set_weak();
                shared_string.address()
            };
            check!(!global.is_empty(), c"!global.IsEmpty()");
            check!(global.is_weak(), c"global.IsWeak()");
            i_client
                .heap_mut()
                .collect_garbage_shared(i_client.main_thread_local_heap(), GarbageCollectionReason::Testing);
            check!(global.is_weak(), c"global.IsWeak()");
            check!(!global.is_empty(), c"!global.IsEmpty()");
            // Make sure `object_address` isn't optimized away.
            check_eq!(
                Utils::open_direct_handle_string(global.get(client).deref()).deref().address(),
                object_address,
                c"(*Utils::OpenDirectHandle(*global.Get(client)))->address() == object_address"
            );
        }
        client.dispose();
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.test.main_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr_wakeup_task(Ptr::to(
                &mut rt::scoped(make_unique_wakeup_task(
                    self.test.i_main_isolate(),
                    self.test.main_isolate_wakeup_counter(),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_235_VALUE.p() }),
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
        ClientIsolateThreadForConservativePinningScope::destroy(&*this)
    }
}

pub static CLIENT_ISOLATE_THREAD_FOR_CONSERVATIVE_PINNING_SCOPE_VTABLE: rt::Const<(
    rt::VTable<ClientIsolateThreadForConservativePinningScopeVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ClientIsolateThreadForConservativePinningScopeVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestConservativePinningScopeInClientIsolateTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestConservativePinningScopeInClientIsolateTest, base: SharedStringsTest);

impl SharedStringsTestConservativePinningScopeInClientIsolateTest {
    pub unsafe fn test_body(&self) {
        // `v8_flags.conservative_stack_scanning` is constexpr in some builds.
        if V8_FLAGS.conservative_stack_scanning.to_value() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        rt::object!(
            no_scavenger_conservative_object_pinning =
                FlagScope::<bool>::construct(V8_FLAGS.p().scavenger_conservative_object_pinning.p(), false)
        );
        rt::object!(
            no_precise_object_pinning = FlagScope::<bool>::construct(V8_FLAGS.p().precise_object_pinning.p(), false)
        );
        rt::object!(
            no_scavenger_precise_object_pinning =
                FlagScope::<bool>::construct(V8_FLAGS.p().scavenger_precise_object_pinning.p(), false)
        );
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::object!(manual_gc_scope = ManualGCScope::construct(test.i_main_isolate()));
        rt::object!(
            thread =
                ClientIsolateThreadForConservativePinningScope::construct(c"worker".p(), test.p(), manual_gc_scope)
        );
        check!(thread.start(), c"thread.Start()");
        while *test.main_isolate_wakeup_counter() < 1 {
            pump_message_loop(V8::get_current_platform(), test.main_isolate(), MessageLoopBehavior::WaitForWork);
        }
        thread.join();
    }
}

pub static SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_conservative_pinning_scope_in_client_isolate_test_test_info() {
    *SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativePinningScopeInClientIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1029)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1029), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1029), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestConservativePinningScopeInClientIsolateTest>(TestFactoryImpl::<SharedStringsTestConservativePinningScopeInClientIsolateTest>::new_shared_strings_test_conservative_pinning_scope_in_client_isolate_test())).0).release().cast())
    };
}

impl SharedStringsTestConservativePinningScopeInClientIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_CONSERVATIVE_PINNING_SCOPE_IN_CLIENT_ISOLATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestConservativePinningScopeInClientIsolateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestInternalizeWithoutSharedStringTableTest, base: SharedStringsTest);

impl SharedStringsTestInternalizeWithoutSharedStringTableTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = test.i_main_isolate();
        let main_factory = main_isolate.factory();
        let _handle_scope = rt::scoped(HandleScope::new(main_isolate));
        let mut raw_two_byte: [u16; 3] = [2001, 2002, 2003];
        let two_byte = Vector::<u16>::with_data(raw_two_byte.p().cast(), 3);
        // Old generation 1- and 2-byte seq strings are in-place internalizable, but
        // not shared without shared string table.
        let old_one_byte_seq = <DirectHandle<String>>::from_handle(main_factory.new_string_from_ascii_checked(
            SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p().cast(),
            AllocationType::Old,
        ));
        check!(!old_one_byte_seq.is_shared(), c"!old_one_byte_seq->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(old_one_byte_seq.deref().base),
            c"!HeapLayout::InAnySharedSpace(*old_one_byte_seq)"
        );
        let old_two_byte_seq = <DirectHandle<String>>::from_handle(
            main_factory.new_string_from_two_byte(two_byte, AllocationType::Old).to_handle_checked(),
        );
        check!(!old_two_byte_seq.is_shared(), c"!old_two_byte_seq->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(old_two_byte_seq.deref().base),
            c"!HeapLayout::InAnySharedSpace(*old_two_byte_seq)"
        );
        // Internalized strings are not shared without shared string table.
        let seed = HashSeed::from_isolate(main_isolate);
        let one_byte_intern =
            <DirectHandle<String>>::from_handle_internalized_string(main_factory.new_one_byte_internalized_string(
                one_byte_vector(
                    SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p().cast(),
                ),
                StringHasher::hash_sequential_string_i8(
                    SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p().cast(),
                    3,
                    seed,
                    Ptr::null(),
                ),
            ));
        check!(!one_byte_intern.is_shared(), c"!one_byte_intern->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(one_byte_intern.deref().base),
            c"!HeapLayout::InAnySharedSpace(*one_byte_intern)"
        );
        let two_byte_intern =
            <DirectHandle<String>>::from_handle_internalized_string(main_factory.new_two_byte_internalized_string(
                two_byte,
                StringHasher::hash_sequential_string::<u16>(raw_two_byte.p().cast(), 3, seed, Ptr::null()),
            ));
        check!(!two_byte_intern.is_shared(), c"!two_byte_intern->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(two_byte_intern.deref().base),
            c"!HeapLayout::InAnySharedSpace(*two_byte_intern)"
        );
    }
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_internalize_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeWithoutSharedStringTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1059)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1059), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1059), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestInternalizeWithoutSharedStringTableTest>(TestFactoryImpl::<SharedStringsTestInternalizeWithoutSharedStringTableTest>::new_shared_strings_test_internalize_without_shared_string_table_test())).0).release().cast())
    };
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<[i8; 4]> =
    rt::Const::new(rt::chars(b"foo"));

impl SharedStringsTestInternalizeWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_INTERNALIZE_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestInternalizeWithoutSharedStringTableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestInternalizeSharedWithoutSharedStringTableTest, base: SharedStringsTest);

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        rt::scoped!(
            IsolateParkOnDisposeWrapper,
            isolate_wrapper = IsolateParkOnDisposeWrapper::new(test.new_client_isolate(), test.main_isolate())
        );
        let mut main_isolate = test.i_main_isolate();
        let mut main_factory = main_isolate.factory();
        let client_isolate = isolate_wrapper.isolate.cast::<isolate::Isolate>();
        let client_factory = client_isolate.factory();
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        let _client_scope = rt::scoped(HandleScope::new(client_isolate));
        let mut shared_string = <DirectHandle<String>>::new();
        let mut main_internalized = <DirectHandle<String>>::new();
        // Park the client isolate while we do work on the main isolate. Otherwise we
        // could get a deadlock when a global safepoint is requested.
        client_isolate.main_thread_local_isolate().execute_main_thread_while_parked(
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
                shared_string: shared_string.p(),
                main_isolate: main_isolate.p(),
                main_factory: main_factory.p(),
                main_internalized: main_internalized.p(),
            },
        );
        // Internalize shared string on client isolate.
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate_wrapper.isolate));
        let client_internalized = client_factory.internalize_string_direct_handle_string(shared_string);
        // Internalized string is not shared.
        check!(!client_internalized.is_shared(), c"!client_internalized->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(client_internalized.deref().base),
            c"!HeapLayout::InAnySharedSpace(*client_internalized)"
        );
        // Shared string is still shared.
        check!(shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Both have the same, valid hash.
        check!(
            Name::is_hash_field_computed(shared_string.raw_hash_field()),
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(client_internalized.raw_hash_field()),
            c"String::IsHashFieldComputed(client_internalized->raw_hash_field())"
        );
        check_eq!(
            shared_string.hash(),
            client_internalized.hash(),
            c"shared_string->hash() == client_internalized->hash()"
        );
        // Internalized strings on client and main isolate are not the same object.
        check!(!client_internalized.equals(main_internalized), c"!client_internalized.equals(main_internalized)");
        let _cmp = cmp_ne_impl_string(client_internalized.deref(), main_internalized.deref());
        rt::check!(_cmp, v8_fatal, c"*client_internalized != *main_internalized");
        // Internalized strings on client and main isolate are not comparable.
        check!(
            !client_internalized.arrow().arrow().arrow().equals(main_internalized.deref()),
            c"!client_internalized->Equals(*main_internalized)"
        );
    }
}

pub static SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_internalize_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalizeSharedWithoutSharedStringTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1104)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1104), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestInternalizeSharedWithoutSharedStringTableTest>(TestFactoryImpl::<SharedStringsTestInternalizeSharedWithoutSharedStringTableTest>::new_shared_strings_test_internalize_shared_without_shared_string_table_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
    pub shared_string: Ptr<DirectHandle<String>>,
    pub main_isolate: Ptr<Ptr<isolate::Isolate>>,
    pub main_factory: Ptr<Ptr<Factory>>,
    /// Internalize shared string on the main isolate.
    pub main_internalized: Ptr<DirectHandle<String>>,
}

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Create a new shared string on the main isolate.
        let string_length: i32 = 14;
        let internalize = false;
        *self.shared_string.m() =
            create_shared_one_byte_string(*self.main_isolate, *self.main_factory, string_length, internalize).first;
        check!(self.shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space((*self.shared_string).deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Internalize shared string on the main isolate.
        *self.main_internalized.m() = (*self.main_factory).internalize_string_direct_handle_string(*self.shared_string);
        // Internalized string is not shared.
        check!(!self.main_internalized.is_shared(), c"!main_internalized->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space((*self.main_internalized).deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        // Shared string is still shared.
        check!(self.shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space((*self.shared_string).deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check_shared_string_is_equal_copy(*self.shared_string, *self.main_internalized);
        // Both have the same, valid hash.
        check!(
            Name::is_hash_field_computed(self.shared_string.raw_hash_field()),
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(self.main_internalized.raw_hash_field()),
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        check_eq!(
            self.shared_string.hash(),
            self.main_internalized.hash(),
            c"shared_string->hash() == main_internalized->hash()"
        );
    }
}

impl SharedStringsTestInternalizeSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_INTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestInternalizeSharedWithoutSharedStringTableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestLookupSharedWithoutSharedStringTableTest, base: SharedStringsTest);

impl SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = test.i_main_isolate();
        let main_factory = main_isolate.factory();
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new string on the main isolate and internalize it.
        let string_length: i32 = 14;
        let internalize = true;
        let pair { first: shared_string, second: maybe_internalized_string } =
            create_shared_one_byte_string(main_isolate, main_factory, string_length, internalize);
        let main_pre_internalized = maybe_internalized_string.to_handle_checked();
        check!(shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check!(!main_pre_internalized.is_shared(), c"!main_pre_internalized->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(main_pre_internalized.deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_pre_internalized)"
        );
        // Internalize shared string on the main isolate.
        let main_internalized = main_factory.internalize_string_direct_handle_string(shared_string);
        // Internalized string is not shared and equal to |main_pre_internalized|
        check!(!main_internalized.is_shared(), c"!main_internalized->IsShared()");
        check!(
            !HeapLayout::in_any_shared_space(main_internalized.deref().base),
            c"!HeapLayout::InAnySharedSpace(*main_internalized)"
        );
        let _cmp = cmp_eq_impl_tagged_tagged(main_internalized.deref(), main_pre_internalized.deref());
        rt::check!(_cmp, v8_fatal, c"*main_internalized == *main_pre_internalized");
        // Shared string is still a sequential one-byte string.
        check_eq!(
            shared_string.map().instance_type(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE,
            c"shared_string->map()->instance_type() == InstanceType::SHARED_SEQ_ONE_BYTE_STRING_TYPE"
        );
        // Shared string is still shared.
        check!(shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        check_shared_string_is_equal_copy(shared_string, main_internalized);
        // All strings have the same, valid hash.
        check!(
            Name::is_hash_field_computed(shared_string.raw_hash_field()),
            c"String::IsHashFieldComputed(shared_string->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(main_internalized.raw_hash_field()),
            c"String::IsHashFieldComputed(main_internalized->raw_hash_field())"
        );
        check!(
            Name::is_hash_field_computed(main_pre_internalized.raw_hash_field()),
            c"String::IsHashFieldComputed(main_pre_internalized->raw_hash_field())"
        );
        check_eq!(
            shared_string.hash(),
            main_internalized.hash(),
            c"shared_string->hash() == main_internalized->hash()"
        );
        check_eq!(
            main_internalized.hash(),
            main_pre_internalized.hash(),
            c"main_internalized->hash() == main_pre_internalized->hash()"
        );
    }
}

pub static SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_lookup_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"LookupSharedWithoutSharedStringTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1175)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1175), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1175), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestLookupSharedWithoutSharedStringTableTest>(TestFactoryImpl::<SharedStringsTestLookupSharedWithoutSharedStringTableTest>::new_shared_strings_test_lookup_shared_without_shared_string_table_test())).0).release().cast())
    };
}

impl SharedStringsTestLookupSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_LOOKUP_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestLookupSharedWithoutSharedStringTableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    pub base: SharedStringsTest,
}

rt::derives!(SharedStringsTestExternalizeSharedWithoutSharedStringTableTest, base: SharedStringsTest);

impl SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    pub unsafe fn test_body(&self) {
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        rt::object!(shared_strings = FlagScope::<bool>::construct(V8_FLAGS.p().shared_strings.p(), true));
        FlagList::enforce_flag_implications();
        rt::scoped!(MultiClientIsolateTest, test = MultiClientIsolateTest::new());
        let main_isolate = test.i_main_isolate();
        let main_factory = main_isolate.factory();
        let _main_scope = rt::scoped(HandleScope::new(main_isolate));
        // Create a new shared string on the main isolate.
        let string = <DirectHandle<String>>::from_handle(main_factory.new_string_from_ascii_checked(
            SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE.p().cast(),
            AllocationType::Old,
        ));
        let shared_string = String::share_direct_handle(main_isolate, string);
        check!(!string.is_shared(), c"!string->IsShared()");
        check!(!HeapLayout::in_any_shared_space(string.deref().base), c"!HeapLayout::InAnySharedSpace(*string)");
        check!(shared_string.is_shared(), c"shared_string->IsShared()");
        check!(
            HeapLayout::in_any_shared_space(shared_string.deref().base),
            c"HeapLayout::InAnySharedSpace(*shared_string)"
        );
        // Original string can be externalized.
        check!(
            string.supports_externalization(StringEncoding::ONE_BYTE_ENCODING),
            c"string->SupportsExternalization(v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
        // Shared string can't be externalized.
        check!(
            !shared_string.supports_externalization(StringEncoding::ONE_BYTE_ENCODING),
            c"!shared_string->SupportsExternalization( v8::String::Encoding::ONE_BYTE_ENCODING)"
        );
    }
}

pub static SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_shared_strings_test_externalize_shared_without_shared_string_table_test_test_info() {
    *SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SharedStringsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalizeSharedWithoutSharedStringTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1222)).0), get_type_id_shared_strings_test(), SuiteApiResolver::<SharedStringsTest>::get_set_up_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1222), SuiteApiResolver::<SharedStringsTest>::get_tear_down_case_or_suite(c"../../test/unittests/strings/shared-strings-unittest.cc".p(), 1222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSharedStringsTestExternalizeSharedWithoutSharedStringTableTest>(TestFactoryImpl::<SharedStringsTestExternalizeSharedWithoutSharedStringTableTest>::new_shared_strings_test_externalize_shared_without_shared_string_table_test())).0).release().cast())
    };
}

/// Create a new shared string on the main isolate.
pub static SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_TEST_BODY_RAW_ONE_BYTE: rt::Const<
    [i8; 17],
> = rt::Const::new(rt::chars(b"foobarstringtest"));

impl SharedStringsTestExternalizeSharedWithoutSharedStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        SharedStringsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SHARED_STRINGS_TEST_EXTERNALIZE_SHARED_WITHOUT_SHARED_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedStringsTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: SharedStringsTestExternalizeSharedWithoutSharedStringTableTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
