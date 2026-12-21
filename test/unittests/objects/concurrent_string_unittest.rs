// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-string-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder,
};
use crate::lib::memory::{
    UniquePtrConcurrentStringTestInspectOneByteExternalizingTest,
    UniquePtrConcurrentStringTestInspectOneByteExternalizingThinStringTest,
    UniquePtrConcurrentStringTestInspectTwoByteExternalizingTest,
    UniquePtrConcurrentStringTestInspectTwoByteExternalizingThinStringTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationHint, AllocationType, ThreadKind};
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::numbers::conversions::try_string_to_double;
use crate::src::objects::heap_object::{
    is_external_one_byte_string_heap_object, is_external_string_heap_object, is_external_two_byte_string_heap_object,
    is_internalized_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::string::String;
use crate::src::utils::allocation::{delete_array, new_array, str_dup};
use crate::src::utils::memcopy::copy_chars_u16_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_eq_3, expect_ne_4, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Adapted from cctest/test-api.cc, and
/// test/cctest/heap/test-external-string-tracker.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
    pub length: usize,
}

rt::derives!(TestOneByteResource, base: ExternalOneByteStringResource);

impl TestOneByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length: rt::strlen(data) };
        this.vptr = Ptr::new(rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_ONE_BYTE_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalOneByteStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOneByteResourceVtable {
    pub destroy: unsafe fn(*mut TestOneByteResource),
    pub delete: unsafe fn(*mut TestOneByteResource),
    pub is_cacheable: unsafe fn(*const TestOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestOneByteResource),
    pub lock: unsafe fn(*const TestOneByteResource),
    pub unlock: unsafe fn(*const TestOneByteResource),
    pub data: unsafe fn(*const TestOneByteResource) -> *const i8,
    pub length: unsafe fn(*const TestOneByteResource) -> usize,
}

pub static TEST_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

/// Adapted from cctest/test-api.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResource {
    pub base: ExternalStringResource,
    pub data: Ptr<u16>,
    pub length: usize,
}

rt::derives!(TestTwoByteResource, base: ExternalStringResource);

impl TestTwoByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<u16>) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.vptr = Ptr::new(rt::table!(TEST_TWO_BYTE_RESOURCE_VTABLE));
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_TWO_BYTE_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTwoByteResourceVtable {
    pub destroy: unsafe fn(*mut TestTwoByteResource),
    pub delete: unsafe fn(*mut TestTwoByteResource),
    pub is_cacheable: unsafe fn(*const TestTwoByteResource) -> bool,
    pub unaccount: unsafe fn(*mut TestTwoByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestTwoByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestTwoByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestTwoByteResource),
    pub lock: unsafe fn(*const TestTwoByteResource),
    pub unlock: unsafe fn(*const TestTwoByteResource),
    pub data: unsafe fn(*const TestTwoByteResource) -> *const u16,
    pub length: unsafe fn(*const TestTwoByteResource) -> usize,
}

pub static TEST_TWO_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestTwoByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestTwoByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const u16 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThread {
    pub base: Thread,
    pub isolate: Ptr<isolate::Isolate>,
    pub str_: Handle_2<String>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sema_started: Ptr<Semaphore>,
    pub length: usize,
    pub chars: vector<u16, allocator<u16>>,
}

rt::derives!(ConcurrentStringThread, base: Thread);

impl ConcurrentStringThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentStringThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.chars.destroy();
        self.ph.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<isolate::Isolate>,
        str_: Handle_2<String>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        sema_started: Ptr<Semaphore>,
        chars: Ptr<vector<u16, allocator<u16>>>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_STRING_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().str_ = str_;
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().sema_started = sema_started;
        self.m().length = chars.size();
        self.m().chars = vector::new_copy(chars);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        local_isolate.heap_mut().attach_persistent_handles(unique_ptr::new_move(self.ph.p()));
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_isolate.heap_mut()));
        self.sema_started.signal();
        // Check the three operations we do from the StringRef concurrently: get the
        // string, the nth character, and convert into a double.
        expect_eq_3!(
            Ptr::to(&mut self.str_.length_with_acquire_load_tag(ACQUIRE_LOAD)),
            Ptr::to(&mut (self.length as u32)),
            c"str_->length(kAcquireLoad)",
            c"static_cast<uint32_t>(length_)",
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            94
        );
        let mut i: u32 = 0;
        while (i as usize) < self.length {
            {
                expect_eq_2!(
                    Ptr::to(&mut self.str_.get_with_local_isolate(i, local_isolate)),
                    self.chars.index_mut(i as usize),
                    u16,
                    u16,
                    c"str_->Get(i, &local_isolate)",
                    c"chars_[i]",
                    c"../../test/unittests/objects/concurrent-string-unittest.cc",
                    96
                );
            }
            i = i.wrapping_add(1);
        }
        expect_eq_2!(
            Ptr::to(&mut try_string_to_double(local_isolate, DirectHandle::from_handle(self.str_), 23)).value_move(),
            Ptr::to(&mut 28.123456789),
            f64,
            f64,
            c"TryStringToDouble(&local_isolate, str_).value()",
            c"28.123456789",
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            98
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringThread),
    pub delete: unsafe fn(*mut ConcurrentStringThread),
    pub run: unsafe fn(*mut ConcurrentStringThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentStringThread),
    pub dispatch: unsafe fn(*mut ConcurrentStringThread),
}

pub static CONCURRENT_STRING_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentStringThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentStringThreadVtable {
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

/// Inspect a one byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentStringTestInspectOneByteExternalizingTest, base: TestWithContext);

impl ConcurrentStringTestInspectOneByteExternalizingTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // Crate an internalized one-byte string.
        let raw_string = c"28.123456789".p();
        let one_byte_string =
            factory.internalize_string_string(factory.new_string_from_ascii_checked(raw_string, AllocationType::Young));
        expect_true!(
            one_byte_string.is_one_byte_representation(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"one_byte_string->IsOneByteRepresentation()",
            121
        );
        expect_true!(
            !is_external_string_heap_object(one_byte_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*one_byte_string)",
            122
        );
        expect_true!(
            is_internalized_string_heap_object(one_byte_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*one_byte_string)",
            123
        );
        let persistent_string = ph.new_handle_handle(one_byte_string);
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::new());
        let mut i: u32 = 0;
        while i < one_byte_string.length() {
            chars.push_back_move(one_byte_string.get(i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ConcurrentStringThread, default_delete<ConcurrentStringThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentStringThread>()).cast::<ConcurrentStringThread>();
            let a = TestWithIsolate::i_isolate(self);
            let a_2 = unique_ptr::new_move(ph.p());
            rt::scoped!(vector<u16, allocator<u16>>, t = vector::new_copy(chars.p()));
            p.construct(a, persistent_string, a_2, sema_started, t.p());
            unique_ptr::<ConcurrentStringThread, default_delete<ConcurrentStringThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"thread->Start()",
            136
        );
        sema_started.wait();
        // Externalize it to a one-byte external string.
        // We need to use str_dup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        expect_true!(
            String::make_external_external_one_byte_string_resource(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(one_byte_string),
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(raw_string))
                )
                .cast()
            ),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"String::MakeExternal(i_isolate(), one_byte_string, new TestOneByteResource(i::StrDup(raw_string)))",
            145
        );
        expect_true!(
            is_external_one_byte_string_heap_object(one_byte_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsExternalOneByteString(*one_byte_string)",
            146
        );
        expect_true!(
            is_internalized_string_heap_object(one_byte_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*one_byte_string)",
            147
        );
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"InspectOneByteExternalizing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 111), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentStringTestInspectOneByteExternalizingTest>(TestFactoryImpl::<ConcurrentStringTestInspectOneByteExternalizingTest>::new_concurrent_string_test_inspect_one_byte_externalizing_test())).0).release().cast())
    };
}

impl ConcurrentStringTestInspectOneByteExternalizingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_TEST_VTABLE));
        // Inspect a one byte string, while the main thread externalizes it.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest),
    pub setup:
        unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectOneByteExternalizingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentStringTestInspectOneByteExternalizingTestVtable {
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

/// Inspect a two byte string, while the main thread externalizes it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentStringTestInspectTwoByteExternalizingTest, base: TestWithContext);

impl ConcurrentStringTestInspectTwoByteExternalizingTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let length: i32 = 13;
        let raw = factory
            .new_raw_two_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        copy_chars_u16_u16(raw.get_chars(no_gc).raw(), TWO_BYTE_ARRAY.p().raw() as *const u16, length as usize);
        let mut two_bytes_string = Handle_2::<String>::from_handle(raw);
        two_bytes_string = factory.internalize_string_string(two_bytes_string);
        expect_true!(
            two_bytes_string.is_two_byte_representation(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"two_bytes_string->IsTwoByteRepresentation()",
            172
        );
        expect_true!(
            !is_external_string_heap_object(two_bytes_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*two_bytes_string)",
            173
        );
        expect_true!(
            is_internalized_string_heap_object(two_bytes_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*two_bytes_string)",
            174
        );
        let persistent_string = ph.new_handle_handle(two_bytes_string);
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::new());
        let mut i: u32 = 0;
        while i < two_bytes_string.length() {
            chars.push_back_move(two_bytes_string.get(i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ConcurrentStringThread, default_delete<ConcurrentStringThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentStringThread>()).cast::<ConcurrentStringThread>();
            let a = TestWithIsolate::i_isolate(self);
            let a_2 = unique_ptr::new_move(ph.p());
            rt::scoped!(vector<u16, allocator<u16>>, t = vector::new_copy(chars.p()));
            p.construct(a, persistent_string, a_2, sema_started, t.p());
            unique_ptr::<ConcurrentStringThread, default_delete<ConcurrentStringThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"thread->Start()",
            185
        );
        sema_started.wait();
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = new_array::<u16>((length + 1) as usize);
        rt::memmove_inline(resource_data, TWO_BYTE_ARRAY.p().cast::<u16>(), 26usize);
        *resource_data.offset(length as isize).m() = 0;
        expect_true!(
            String::make_external(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(two_bytes_string),
                rt::new_at(
                    rt::operator_new(size_of::<TestTwoByteResource>()).cast::<TestTwoByteResource>(),
                    TestTwoByteResource::new(resource_data)
                )
                .cast()
            ),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"String::MakeExternal(i_isolate(), two_bytes_string, new TestTwoByteResource(resource_data))",
            196
        );
        expect_true!(
            is_external_two_byte_string_heap_object(two_bytes_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsExternalTwoByteString(*two_bytes_string)",
            197
        );
        expect_true!(
            is_internalized_string_heap_object(two_bytes_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*two_bytes_string)",
            198
        );
        thread.join();
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_two_byte_externalizing_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"InspectTwoByteExternalizing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 153), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentStringTestInspectTwoByteExternalizingTest>(TestFactoryImpl::<ConcurrentStringTestInspectTwoByteExternalizingTest>::new_concurrent_string_test_inspect_two_byte_externalizing_test())).0).release().cast())
    };
}

pub static TWO_BYTE_ARRAY: rt::Const<[u16; 13]> = rt::Const::new([
    0x2028,
    b'2' as u16,
    b'8' as u16,
    b'.' as u16,
    b'1' as u16,
    b'2' as u16,
    b'3' as u16,
    b'4' as u16,
    b'5' as u16,
    b'6' as u16,
    b'7' as u16,
    b'8' as u16,
    b'9' as u16,
]);

impl ConcurrentStringTestInspectTwoByteExternalizingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_VTABLE));
        // Inspect a two byte string, while the main thread externalizes it.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest),
    pub setup:
        unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectTwoByteExternalizingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentStringTestInspectTwoByteExternalizingTestVtable {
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

/// Inspect a one byte string, while the main thread externalizes it. Same as
/// InspectOneByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentStringTestInspectOneByteExternalizingThinStringTest, base: TestWithContext);

impl ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    pub unsafe fn test_body(&self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
            return;
        }
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // Create a string.
        let raw_string = c"28.123456789".p();
        let thin_string = factory.new_string_from_ascii_checked(raw_string, AllocationType::Young);
        expect_true!(
            !is_external_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*thin_string)",
            218
        );
        expect_true!(
            !is_internalized_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsInternalizedString(*thin_string)",
            219
        );
        // Crate an internalized one-byte version of that string string.
        let internalized_string = <DirectHandle<String>>::from_handle(factory.internalize_string_string(thin_string));
        expect_true!(
            internalized_string.is_one_byte_representation(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"internalized_string->IsOneByteRepresentation()",
            224
        );
        expect_true!(
            !is_external_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*internalized_string)",
            225
        );
        expect_true!(
            is_internalized_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*internalized_string)",
            226
        );
        // We now should have an internalized string, and a thin string pointing to
        // it.
        expect_true!(
            is_thin_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsThinString(*thin_string)",
            230
        );
        expect_ne_4!(
            Ptr::to(&mut thin_string.deref()),
            Ptr::to(&mut internalized_string.deref()),
            String,
            c"*thin_string",
            c"*internalized_string",
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            231
        );
        let persistent_string = ph.new_handle_handle(thin_string);
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::new());
        let mut i: u32 = 0;
        while i < thin_string.length() {
            chars.push_back_move(thin_string.get(i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ConcurrentStringThread, default_delete<ConcurrentStringThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentStringThread>()).cast::<ConcurrentStringThread>();
            let a = TestWithIsolate::i_isolate(self);
            let a_2 = unique_ptr::new_move(ph.p());
            rt::scoped!(vector<u16, allocator<u16>>, t = vector::new_copy(chars.p()));
            p.construct(a, persistent_string, a_2, sema_started, t.p());
            unique_ptr::<ConcurrentStringThread, default_delete<ConcurrentStringThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"thread->Start()",
            244
        );
        sema_started.wait();
        // Externalize it to a one-byte external string.
        // We need to use str_dup in this case since the TestOneByteResource will get
        // ownership of raw_string otherwise.
        expect_true!(
            String::make_external_external_one_byte_string_resource(
                TestWithIsolate::i_isolate(self),
                internalized_string,
                rt::new_at(
                    rt::operator_new(size_of::<TestOneByteResource>()).cast::<TestOneByteResource>(),
                    TestOneByteResource::new(str_dup(raw_string))
                )
                .cast()
            ),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"String::MakeExternal(i_isolate(), internalized_string, new TestOneByteResource(i::StrDup(raw_string)))",
            253
        );
        expect_true!(
            is_external_one_byte_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsExternalOneByteString(*internalized_string)",
            254
        );
        expect_true!(
            is_internalized_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*internalized_string)",
            255
        );
        // Check that the thin string is unmodified.
        expect_true!(
            !is_external_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*thin_string)",
            258
        );
        expect_true!(
            !is_internalized_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsInternalizedString(*thin_string)",
            259
        );
        expect_true!(
            is_thin_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsThinString(*thin_string)",
            260
        );
        thread.join();
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_one_byte_externalizing_thin_string_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"InspectOneByteExternalizing_ThinString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 205), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentStringTestInspectOneByteExternalizingThinStringTest>(TestFactoryImpl::<ConcurrentStringTestInspectOneByteExternalizingThinStringTest>::new_concurrent_string_test_inspect_one_byte_externalizing_thin_string_test())).0).release().cast())
    };
}

impl ConcurrentStringTestInspectOneByteExternalizingThinStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE));
        // Inspect a one byte string, while the main thread externalizes it. Same as
        // InspectOneByteExternalizing, but using thin strings.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest),
    pub setup: unsafe fn(
        *mut ConcurrentStringTestInspectOneByteExternalizingThinStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_ONE_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentStringTestInspectOneByteExternalizingThinStringTestVtable {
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

/// Inspect a two byte string, while the main thread externalizes it. Same as
/// InspectTwoByteExternalizing, but using thin strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentStringTestInspectTwoByteExternalizingThinStringTest, base: TestWithContext);

impl ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    pub unsafe fn test_body(&self) {
        // We will not create a thin string if single_generation is turned on.
        if FlagValues::SINGLE_GENERATION.to_value() {
            return;
        }
        // We don't create ThinStrings immediately when using the forwarding table.
        if FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
            return;
        }
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let factory = TestWithIsolate::i_isolate(self).factory();
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // Create an internalized two-byte string. Content includes a non-ASCII
        // char to keep the two-byte representation through internalization.
        let length: i32 = 13;
        let raw = factory
            .new_raw_two_byte_string(length as u32, AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        copy_chars_u16_u16(
            raw.get_chars(no_gc).raw(),
            TEST_BODY_TWO_BYTE_ARRAY.p().raw() as *const u16,
            length as usize,
        );
        let thin_string = Handle_2::<String>::from_handle(raw);
        let internalized_string = <DirectHandle<String>>::from_handle(factory.internalize_string_string(thin_string));
        expect_true!(
            internalized_string.is_two_byte_representation(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"internalized_string->IsTwoByteRepresentation()",
            292
        );
        expect_true!(
            !is_external_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*internalized_string)",
            293
        );
        expect_true!(
            is_internalized_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*internalized_string)",
            294
        );
        let persistent_string = ph.new_handle_handle(thin_string);
        rt::scoped!(vector<u16, allocator<u16>>, chars = vector::<u16, allocator<u16>>::new());
        let mut i: u32 = 0;
        while i < thin_string.length() {
            chars.push_back_move(thin_string.get(i));
            i += 1;
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ConcurrentStringThread, default_delete<ConcurrentStringThread>>, thread = {
            let p = rt::operator_new(size_of::<ConcurrentStringThread>()).cast::<ConcurrentStringThread>();
            let a = TestWithIsolate::i_isolate(self);
            let a_2 = unique_ptr::new_move(ph.p());
            rt::scoped!(vector<u16, allocator<u16>>, t = vector::new_copy(chars.p()));
            p.construct(a, persistent_string, a_2, sema_started, t.p());
            unique_ptr::<ConcurrentStringThread, default_delete<ConcurrentStringThread>>::with_ptr(p)
        });
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"thread->Start()",
            305
        );
        sema_started.wait();
        // Externalize it to a two-bytes external string. The resource needs to
        // match the string content so we copy the array into a NUL-terminated
        // heap buffer that the resource takes ownership of.
        let resource_data = new_array::<u16>((length + 1) as usize);
        rt::memmove_inline(resource_data, TEST_BODY_TWO_BYTE_ARRAY.p().cast::<u16>(), 26usize);
        *resource_data.offset(length as isize).m() = 0;
        expect_true!(
            String::make_external(
                TestWithIsolate::i_isolate(self),
                internalized_string,
                rt::new_at(
                    rt::operator_new(size_of::<TestTwoByteResource>()).cast::<TestTwoByteResource>(),
                    TestTwoByteResource::new(resource_data)
                )
                .cast()
            ),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"String::MakeExternal(i_isolate(), internalized_string, new TestTwoByteResource(resource_data))",
            316
        );
        expect_true!(
            is_external_two_byte_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsExternalTwoByteString(*internalized_string)",
            317
        );
        expect_true!(
            is_internalized_string_heap_object(internalized_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsInternalizedString(*internalized_string)",
            318
        );
        // Check that the thin string is unmodified.
        expect_true!(
            !is_external_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsExternalString(*thin_string)",
            321
        );
        expect_true!(
            !is_internalized_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"!IsInternalizedString(*thin_string)",
            322
        );
        expect_true!(
            is_thin_string_heap_object(thin_string.deref().base),
            c"../../test/unittests/objects/concurrent-string-unittest.cc",
            c"IsThinString(*thin_string)",
            323
        );
        thread.join();
    }
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_concurrent_string_test_inspect_two_byte_externalizing_thin_string_test_test_info() {
    *CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentStringTest".p(), rt::zeroed!(allocator<i8>))).0), c"InspectTwoByteExternalizing_ThinString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 267), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-string-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentStringTestInspectTwoByteExternalizingThinStringTest>(TestFactoryImpl::<ConcurrentStringTestInspectTwoByteExternalizingThinStringTest>::new_concurrent_string_test_inspect_two_byte_externalizing_thin_string_test())).0).release().cast())
    };
}

pub static TEST_BODY_TWO_BYTE_ARRAY: rt::Const<[u16; 13]> = rt::Const::new([
    0x2028,
    b'2' as u16,
    b'8' as u16,
    b'.' as u16,
    b'1' as u16,
    b'2' as u16,
    b'3' as u16,
    b'4' as u16,
    b'5' as u16,
    b'6' as u16,
    b'7' as u16,
    b'8' as u16,
    b'9' as u16,
]);

impl ConcurrentStringTestInspectTwoByteExternalizingThinStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE));
        // Inspect a two byte string, while the main thread externalizes it. Same as
        // InspectTwoByteExternalizing, but using thin strings.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub delete: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub set_up: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub tear_down: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub test_body: unsafe fn(*mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest),
    pub setup: unsafe fn(
        *mut ConcurrentStringTestInspectTwoByteExternalizingThinStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_STRING_TEST_INSPECT_TWO_BYTE_EXTERNALIZING_THIN_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConcurrentStringTestInspectTwoByteExternalizingThinStringTestVtable {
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
