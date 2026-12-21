// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/direct-handles-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::memory::{
    ConstructWithIsolate, UniquePtrDirectHandleVectorTestUninitializedMajorGCTest,
    UniquePtrDirectHandleVectorTestUninitializedMinorGCTest,
    UniquePtrDirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
    UniquePtrDirectHandlesContainerTestSmallVectorBigTest,
    UniquePtrDirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest,
    UniquePtrDirectHandlesContainerTestSmallVectorSmallTest,
    UniquePtrDirectHandlesContainerTestVectorInBackgroundThreadTest, UniquePtrDirectHandlesContainerTestVectorTest,
    UniquePtrDirectHandlesTestCreateDirectHandleFromLocalTest,
    UniquePtrDirectHandlesTestCreateLocalFromDirectHandleTest, UniquePtrDirectHandlesTestCreateMaybeDirectHandleTest,
    UniquePtrDirectHandlesTestCreateMaybeDirectObjectHandleTest, UniquePtrDirectHandlesTestHandleNullTest,
    UniquePtrDirectHandlesTestIsIdenticalToTest, UniquePtrDirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest,
    UniquePtrHeapNumberDirectHandleSmallVector, UniquePtrHeapNumberDirectHandleVector, allocator, make_unique,
    make_unique_isolate,
};
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector, Handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::objects::string;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_gt,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateDirectHandleFromLocalTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestCreateDirectHandleFromLocalTest, base: TestWithIsolate);

impl DirectHandlesTestCreateDirectHandleFromLocalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let foo = String::new_from_utf8_literal_with_type::<4, 4>(
            self.isolate(),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        );
        let direct = Utils::open_direct_handle_string(foo.deref());
        let handle = Utils::open_indirect_handle_string(foo.deref());
        expect_eq_2!(
            Ptr::to(&mut direct.deref()),
            Ptr::to(&mut handle.deref()),
            Tagged<string::String>,
            Tagged<string::String>,
            c"*direct",
            c"*handle",
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            26
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateDirectHandleFromLocal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 19), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestCreateDirectHandleFromLocalTest>(TestFactoryImpl::<DirectHandlesTestCreateDirectHandleFromLocalTest>::new_direct_handles_test_create_direct_handle_from_local_test())).0).release().cast())
    };
}

impl DirectHandlesTestCreateDirectHandleFromLocalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_TEST_CREATE_DIRECT_HANDLE_FROM_LOCAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateDirectHandleFromLocalTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateDirectHandleFromLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_DIRECT_HANDLE_FROM_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateDirectHandleFromLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestCreateDirectHandleFromLocalTestVtable {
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
pub struct DirectHandlesTestHandleNullTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestHandleNullTest, base: TestWithIsolate);

impl DirectHandlesTestHandleNullTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let n = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::with_usize(NULL_ADDRESS),
            self.i_isolate(),
        );
        expect_false_2!(n.is_null(), c"../../test/unittests/heap/direct-handles-unittest.cc", c"n.is_null()", 33);
    }
}

pub static DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_handle_null_test_test_info() {
    *DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(
                &mut rt::scoped(crate::lib::string::string::with_value(
                    c"DirectHandlesTest".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            c"HandleNull".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(crate::lib::string::string::with_value(
                            c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    29,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                29,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                29,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestHandleNullTest>(
                    TestFactoryImpl::<DirectHandlesTestHandleNullTest>::new_direct_handles_test_handle_null_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DirectHandlesTestHandleNullTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestHandleNullTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub delete: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestHandleNullTest),
    pub setup: unsafe fn(*mut DirectHandlesTestHandleNullTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_HANDLE_NULL_TEST_VTABLE: rt::Const<
    (rt::VTable<DirectHandlesTestHandleNullTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestHandleNullTestVtable {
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
pub struct DirectHandlesTestCreateLocalFromDirectHandleTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestCreateLocalFromDirectHandleTest, base: TestWithIsolate);

impl DirectHandlesTestCreateLocalFromDirectHandleTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let handle = self.i_isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young);
        let direct = <DirectHandle<string::String>>::from_handle(handle);
        let l1 = Utils::to_local_string(direct);
        let l2 = Utils::to_local::<string::String, _, String>(handle);
        expect_eq_2!(
            l1.p(),
            l2.p(),
            Local<String>,
            Local<String>,
            c"l1",
            c"l2",
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            45
        );
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_local_from_direct_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateLocalFromDirectHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 36)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 36), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 36), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestCreateLocalFromDirectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateLocalFromDirectHandleTest>::new_direct_handles_test_create_local_from_direct_handle_test())).0).release().cast())
    };
}

impl DirectHandlesTestCreateLocalFromDirectHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateLocalFromDirectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateLocalFromDirectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_LOCAL_FROM_DIRECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateLocalFromDirectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestCreateLocalFromDirectHandleTestVtable {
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
pub struct DirectHandlesTestCreateMaybeDirectHandleTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestCreateMaybeDirectHandleTest, base: TestWithIsolate);

impl DirectHandlesTestCreateMaybeDirectHandleTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let handle = self.i_isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young);
        let direct = <DirectHandle<string::String>>::from_handle(handle);
        let maybe_direct = MaybeDirectHandle::from_direct_handle(direct);
        let maybe_handle = MaybeHandle::<string::String>::from_handle(handle);
        expect_eq_2!(
            Ptr::to(&mut maybe_direct.to_handle_checked().deref()),
            Ptr::to(&mut maybe_handle.to_handle_checked().deref()),
            Tagged<string::String>,
            Tagged<string::String>,
            c"*maybe_direct.ToHandleChecked()",
            c"*maybe_handle.ToHandleChecked()",
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            57
        );
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_maybe_direct_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateMaybeDirectHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 48), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestCreateMaybeDirectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateMaybeDirectHandleTest>::new_direct_handles_test_create_maybe_direct_handle_test())).0).release().cast())
    };
}

impl DirectHandlesTestCreateMaybeDirectHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateMaybeDirectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestCreateMaybeDirectHandleTestVtable {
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
pub struct DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestCreateMaybeDirectObjectHandleTest, base: TestWithIsolate);

impl DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let handle = self.i_isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young);
        let direct = <DirectHandle<string::String>>::from_handle(handle);
        let maybe_direct = MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle(direct));
        let maybe_handle = MaybeObjectHandle::with_object(Handle::from_handle(handle));
        expect_eq_2!(Ptr::to(&mut maybe_direct.deref()), Ptr::to(&mut maybe_handle.deref()), TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>, c"*maybe_direct", c"*maybe_handle", c"../../test/unittests/heap/direct-handles-unittest.cc", 69);
    }
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_create_maybe_direct_object_handle_test_test_info() {
    *DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateMaybeDirectObjectHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 60)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 60), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 60), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestCreateMaybeDirectObjectHandleTest>(TestFactoryImpl::<DirectHandlesTestCreateMaybeDirectObjectHandleTest>::new_direct_handles_test_create_maybe_direct_object_handle_test())).0).release().cast())
    };
}

impl DirectHandlesTestCreateMaybeDirectObjectHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub delete: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest),
    pub setup: unsafe fn(*mut DirectHandlesTestCreateMaybeDirectObjectHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_CREATE_MAYBE_DIRECT_OBJECT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestCreateMaybeDirectObjectHandleTestVtable {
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
pub struct DirectHandlesTestIsIdenticalToTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestIsIdenticalToTest, base: TestWithIsolate);

impl DirectHandlesTestIsIdenticalToTest {
    pub unsafe fn test_body(&self) {
        let d1 = <DirectHandle<string::String>>::from_handle(
            self.i_isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let d2 = d1;
        let d3 = <DirectHandle<string::String>>::from_handle(
            self.i_isolate().factory().new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
        );
        let d4 = <DirectHandle<string::String>>::new();
        let d5 = <DirectHandle<string::String>>::new();
        expect_true!(
            d1.is_identical_to_direct_handle(d2),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d2)",
            82
        );
        expect_true!(
            d2.is_identical_to_direct_handle(d1),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d2.is_identical_to(d1)",
            83
        );
        expect_false!(
            d1.is_identical_to_direct_handle(d3),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d3)",
            84
        );
        expect_false!(
            d1.is_identical_to_direct_handle(d4),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d4)",
            85
        );
        expect_false!(
            d4.is_identical_to_direct_handle(d1),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d4.is_identical_to(d1)",
            86
        );
        expect_true_2!(
            d4.is_identical_to_direct_handle(d5),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d4.is_identical_to(d5)",
            87
        );
    }
}

pub static DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_is_identical_to_test_test_info() {
    *DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(
                &mut rt::scoped(crate::lib::string::string::with_value(
                    c"DirectHandlesTest".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            c"IsIdenticalTo".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(crate::lib::string::string::with_value(
                            c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    72,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                72,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/direct-handles-unittest.cc".p(),
                72,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestIsIdenticalToTest>(
                    TestFactoryImpl::<DirectHandlesTestIsIdenticalToTest>::new_direct_handles_test_is_identical_to_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DirectHandlesTestIsIdenticalToTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestIsIdenticalToTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub delete: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest),
    pub setup: unsafe fn(*mut DirectHandlesTestIsIdenticalToTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_IS_IDENTICAL_TO_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestIsIdenticalToTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestIsIdenticalToTestVtable {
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
pub struct DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest, base: TestWithIsolate);

impl DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    pub unsafe fn test_body(&self) {
        let foo = <DirectHandle<string::String>>::from_handle(
            self.i_isolate().factory().new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let bar = <DirectHandle<string::String>>::from_handle(
            self.i_isolate().factory().new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
        );
        let d1 = MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle(foo));
        let d2 = MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle(foo));
        let d3 = MaybeObjectDirectHandle::with_object(DirectHandle::from_direct_handle(bar));
        let d4 = MaybeObjectDirectHandle::new();
        let d5 = MaybeObjectDirectHandle::new();
        expect_true!(
            d1.is_identical_to(d2.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d2)",
            102
        );
        expect_true!(
            d2.is_identical_to(d1.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d2.is_identical_to(d1)",
            103
        );
        expect_false!(
            d1.is_identical_to(d3.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d3)",
            104
        );
        expect_false!(
            d1.is_identical_to(d4.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d1.is_identical_to(d4)",
            105
        );
        expect_false!(
            d4.is_identical_to(d1.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d4.is_identical_to(d1)",
            106
        );
        expect_true_2!(
            d4.is_identical_to(d5.p()),
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            c"d4.is_identical_to(d5)",
            107
        );
    }
}

pub static DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_test_maybe_object_direct_handle_is_identical_to_test_test_info() {
    *DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"MaybeObjectDirectHandleIsIdenticalTo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 90), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest>(TestFactoryImpl::<DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest>::new_direct_handles_test_maybe_object_direct_handle_is_identical_to_test())).0).release().cast())
    };
}

impl DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub delete: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub set_up: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub tear_down: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub test_body: unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest),
    pub setup:
        unsafe fn(*mut DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_TEST_MAYBE_OBJECT_DIRECT_HANDLE_IS_IDENTICAL_TO_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesTestMaybeObjectDirectHandleIsIdenticalToTestVtable {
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

pub unsafe fn test_container_of_direct_handles_direct_handle_small_vector(
    isolate: Ptr<Isolate>,
    container: Ptr<DirectHandleSmallVector<string::String, 10>>,
    capacity: i32,
) {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let context = Context::make(
        v8_isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(scope = ContextScope::construct(context));
    for i in 0..capacity {
        rt::object!(os = ostringstream::construct());
        os.cast::<ostream>().shl_i32(i);
        rt::temp!(t, crate::lib::string::string);
        container.push_back(<DirectHandle<string::String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(
                ({
                    os.str(t.p());
                    t.live()
                })
                .c_str(),
                AllocationType::Young,
            ),
        ));
    }
    expect_eq!(
        Ptr::to(&mut (capacity as usize)),
        Ptr::to(&mut container.size()),
        usize,
        usize,
        c"static_cast<size_t>(capacity)",
        c"container.size()",
        c"../../test/unittests/heap/direct-handles-unittest.cc",
        327
    );
    let begin = container.begin();
    let end = container.end();
    while !begin.eq(end.p()) {
        {
            let string = *begin.deref();
            expect_false_2!(
                string.is_null(),
                c"../../test/unittests/heap/direct-handles-unittest.cc",
                c"string.is_null()",
                330
            );
        }
        begin.inc();
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            expect_gt!(
                Ptr::to(&mut container.index_mut(i as usize).length()),
                Ptr::to(&mut 0),
                c"container[i]->length()",
                333
            );
            expect_gt!(
                Ptr::to(&mut (*container.index_mut(i as usize)).deref().length()),
                Ptr::to(&mut 0),
                c"(*container[i])->length()",
                334
            );
            let string = Utils::to_local_string(*container.index_mut(i as usize));
            expect_eq_2!(
                i.p(),
                Ptr::to(&mut Ptr::to(&mut string.to_number(context)).to_local_checked().value()),
                i32,
                f64,
                c"i",
                c"string->ToNumber(context).ToLocalChecked()->Value()",
                c"../../test/unittests/heap/direct-handles-unittest.cc",
                336
            );
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_container_of_direct_handles_direct_handle_vector(
    isolate: Ptr<Isolate>,
    container: Ptr<DirectHandleVector<string::String>>,
    capacity: i32,
) {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let context = Context::make(
        v8_isolate,
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(scope = ContextScope::construct(context));
    for i in 0..capacity {
        rt::object!(os = ostringstream::construct());
        os.cast::<ostream>().shl_i32(i);
        rt::temp!(t, crate::lib::string::string);
        container.push_back(<DirectHandle<string::String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(
                ({
                    os.str(t.p());
                    t.live()
                })
                .c_str(),
                AllocationType::Young,
            ),
        ));
    }
    expect_eq!(
        Ptr::to(&mut (capacity as usize)),
        Ptr::to(&mut container.size()),
        usize,
        usize,
        c"static_cast<size_t>(capacity)",
        c"container.size()",
        c"../../test/unittests/heap/direct-handles-unittest.cc",
        327
    );
    let begin = container.begin();
    let end = container.end();
    while !begin.eq(end.p()) {
        {
            let string = *begin.deref();
            expect_false_2!(
                string.is_null(),
                c"../../test/unittests/heap/direct-handles-unittest.cc",
                c"string.is_null()",
                330
            );
        }
        begin.inc();
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            expect_gt!(
                Ptr::to(&mut container.index_mut(i as usize).length()),
                Ptr::to(&mut 0),
                c"container[i]->length()",
                333
            );
            expect_gt!(
                Ptr::to(&mut (*container.index_mut(i as usize)).deref().length()),
                Ptr::to(&mut 0),
                c"(*container[i])->length()",
                334
            );
            let string = Utils::to_local_string(*container.index_mut(i as usize));
            expect_eq_2!(
                i.p(),
                Ptr::to(&mut Ptr::to(&mut string.to_number(context)).to_local_checked().value()),
                i32,
                f64,
                c"i",
                c"string->ToNumber(context).ToLocalChecked()->Value()",
                c"../../test/unittests/heap/direct-handles-unittest.cc",
                336
            );
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThread<Container> {
    pub base: ParkingThread,
    pub isolate: Ptr<Isolate>,
    pub capacity: i32,
    pub _of: PhantomData<Container>,
}

rt::derives!([Container: Copy] ContainerBackgroundThread<Container>, base: ParkingThread);

impl<Container: Copy> ContainerBackgroundThread<Container> {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ContainerBackgroundThreadVtable<Container>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ParkingThread::destroy(self); }
}

impl ContainerBackgroundThread<DirectHandleSmallVector<HeapNumber, 10>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, capacity: i32) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ContainerBackgroundThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_SMALL_VECTOR_VTABLE));
        self.m().isolate = isolate;
        self.m().capacity = capacity;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::object!(DirectHandleSmallVector<HeapNumber, 10>, container = <DirectHandleSmallVector<HeapNumber, 10>>::construct::<LocalIsolate>(isolate));
        let mut i: i32 = 0;
        while i < self.capacity {
            container
                .push_back(<DirectHandle<HeapNumber>>::from_handle(isolate.factory().new_heap_number_old(i as f64)));
            i += 1;
        }
        expect_eq!(
            Ptr::to(&mut (self.capacity as usize)),
            Ptr::to(&mut container.size()),
            usize,
            usize,
            c"static_cast<size_t>(capacity_)",
            c"container.size()",
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            366
        );
        let begin = container.begin();
        let end = container.end();
        while !begin.eq(end.p()) {
            {
                let number = begin.deref();
                expect_false_2!(
                    (*number).is_null(),
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    c"number.is_null()",
                    369
                );
            }
            begin.inc();
        }
        let mut i: i32 = 0;
        while i < self.capacity {
            {
                expect_eq!(
                    i.p(),
                    Ptr::to(&mut container.index_mut(i as usize).value()),
                    i32,
                    f64,
                    c"i",
                    c"container[i]->value()",
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    372
                );
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut (*container.index_mut(i as usize)).deref().value()),
                    i32,
                    f64,
                    c"i",
                    c"(*container[i])->value()",
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    373
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

impl ContainerBackgroundThread<DirectHandleVector<HeapNumber>> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, capacity: i32) {
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ContainerBackgroundThread".p(), 0)));
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_VECTOR_VTABLE));
        self.m().isolate = isolate;
        self.m().capacity = capacity;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(isolate));
        rt::scoped!(
            DirectHandleVector<HeapNumber>,
            container = <DirectHandleVector<HeapNumber>>::from_local_isolate(isolate)
        );
        let mut i: i32 = 0;
        while i < self.capacity {
            container
                .push_back(<DirectHandle<HeapNumber>>::from_handle(isolate.factory().new_heap_number_old(i as f64)));
            i += 1;
        }
        expect_eq!(
            Ptr::to(&mut (self.capacity as usize)),
            Ptr::to(&mut container.size()),
            usize,
            usize,
            c"static_cast<size_t>(capacity_)",
            c"container.size()",
            c"../../test/unittests/heap/direct-handles-unittest.cc",
            366
        );
        let begin = container.begin();
        let end = container.end();
        while !begin.eq(end.p()) {
            {
                let number = begin.deref();
                expect_false_2!(
                    (*number).is_null(),
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    c"number.is_null()",
                    369
                );
            }
            begin.inc();
        }
        let mut i: i32 = 0;
        while i < self.capacity {
            {
                expect_eq!(
                    i.p(),
                    Ptr::to(&mut container.index_mut(i as usize).value()),
                    i32,
                    f64,
                    c"i",
                    c"container[i]->value()",
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    372
                );
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut (*container.index_mut(i as usize)).deref().value()),
                    i32,
                    f64,
                    c"i",
                    c"(*container[i])->value()",
                    c"../../test/unittests/heap/direct-handles-unittest.cc",
                    373
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThreadVtable<Container> {
    pub destroy: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub delete: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub run: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub notify_started_and_dispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub dispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub _of: PhantomData<Container>,
}

pub static CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_SMALL_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThreadVtable<DirectHandleSmallVector<HeapNumber, 10>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ContainerBackgroundThreadVtable::<DirectHandleSmallVector<HeapNumber, 10>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        _of: PhantomData,
    },
},));

pub static CONTAINER_BACKGROUND_THREAD_DIRECT_HANDLE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThreadVtable<DirectHandleVector<HeapNumber>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ContainerBackgroundThreadVtable::<DirectHandleVector<HeapNumber>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        _of: PhantomData,
    },
},));

rt::forward!(ContainerBackgroundThread<DirectHandleSmallVector<HeapNumber, 10>> as ConstructWithIsolate: construct(&self, isolate: Ptr<Isolate>, capacity: i32) = Self::construct);
rt::forward!(ContainerBackgroundThread<DirectHandleVector<HeapNumber>> as ConstructWithIsolate: construct(&self, isolate: Ptr<Isolate>, capacity: i32) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestVectorTest, base: TestWithIsolate);

impl DirectHandlesContainerTestVectorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(
            DirectHandleVector<string::String>,
            vec = <DirectHandleVector<string::String>>::new(self.i_isolate())
        );
        test_container_of_direct_handles_direct_handle_vector(self.i_isolate(), vec.p(), 42);
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_vector_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"Vector".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 385)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 385), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 385), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestVectorTest>(TestFactoryImpl::<DirectHandlesContainerTestVectorTest>::new_direct_handles_container_test_vector_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestVectorTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestVectorTestVtable {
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
pub struct DirectHandlesContainerTestSmallVectorSmallTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestSmallVectorSmallTest, base: TestWithIsolate);

impl DirectHandlesContainerTestSmallVectorSmallTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(DirectHandleSmallVector<string::String, 10>, vec = <DirectHandleSmallVector<string::String, 10>>::construct::<Isolate>(self.i_isolate()));
        test_container_of_direct_handles_direct_handle_small_vector(self.i_isolate(), vec, 7);
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_small_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallVectorSmall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 394)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 394), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 394), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestSmallVectorSmallTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorSmallTest>::new_direct_handles_container_test_small_vector_small_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestSmallVectorSmallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorSmallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorSmallTestVtable {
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
pub struct DirectHandlesContainerTestSmallVectorBigTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestSmallVectorBigTest, base: TestWithIsolate);

impl DirectHandlesContainerTestSmallVectorBigTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(DirectHandleSmallVector<string::String, 10>, vec = <DirectHandleSmallVector<string::String, 10>>::construct::<Isolate>(self.i_isolate()));
        test_container_of_direct_handles_direct_handle_small_vector(self.i_isolate(), vec, 42);
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_big_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallVectorBig".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 403)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 403), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 403), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestSmallVectorBigTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorBigTest>::new_direct_handles_container_test_small_vector_big_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestSmallVectorBigTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest),
    pub setup: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorBigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorBigTestVtable {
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
pub struct DirectHandlesContainerTestVectorInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestVectorInBackgroundThreadTest, base: TestWithIsolate);

impl DirectHandlesContainerTestVectorInBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleVector,
            thread = make_unique_isolate::<DirectHandleVector<HeapNumber>>(self.i_isolate(), 42)
        );
        check!(Thread::start(&thread), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(&thread, self.i_isolate().main_thread_local_isolate());
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_vector_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VectorInBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 412)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 412), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 412), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestVectorInBackgroundThreadTest>(TestFactoryImpl::<DirectHandlesContainerTestVectorInBackgroundThreadTest>::new_direct_handles_container_test_vector_in_background_thread_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestVectorInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestVectorInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest),
    pub setup:
        unsafe fn(*mut DirectHandlesContainerTestVectorInBackgroundThreadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_VECTOR_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestVectorInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestVectorInBackgroundThreadTestVtable {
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
pub struct DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest, base: TestWithIsolate);

impl DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleSmallVector,
            thread = make_unique_isolate::<DirectHandleSmallVector<HeapNumber, 10>>(self.i_isolate(), 7)
        );
        check!(Thread::start(&thread), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(&thread, self.i_isolate().main_thread_local_isolate());
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_small_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallVectorSmallInBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 420), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest>::new_direct_handles_container_test_small_vector_small_in_background_thread_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_SMALL_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorSmallInBackgroundThreadTestVtable {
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
pub struct DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest, base: TestWithIsolate);

impl DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            UniquePtrHeapNumberDirectHandleSmallVector,
            thread = make_unique_isolate::<DirectHandleSmallVector<HeapNumber, 10>>(self.i_isolate(), 42)
        );
        check!(Thread::start(&thread), c"thread->Start()");
        ParkingThread::parked_join_local_isolate(&thread, self.i_isolate().main_thread_local_isolate());
    }
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handles_container_test_small_vector_big_in_background_thread_test_test_info() {
    *DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandlesContainerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallVectorBigInBackgroundThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 428), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest>(TestFactoryImpl::<DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest>::new_direct_handles_container_test_small_vector_big_in_background_thread_test())).0).release().cast())
    };
}

impl DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub delete: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLES_CONTAINER_TEST_SMALL_VECTOR_BIG_IN_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandlesContainerTestSmallVectorBigInBackgroundThreadTestVtable {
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
pub struct DirectHandleVectorTestUninitializedMinorGCTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandleVectorTestUninitializedMinorGCTest, base: TestWithIsolate);

impl DirectHandleVectorTestUninitializedMinorGCTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let _vec = rt::scoped(<DirectHandleVector<string::String>>::new_isolate(self.i_isolate(), 10));
        self.invoke_minor_gc(self.i_isolate());
    }
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handle_vector_test_uninitialized_minor_gc_test_test_info() {
    *DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandleVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"UninitializedMinorGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 476), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandleVectorTestUninitializedMinorGCTest>(TestFactoryImpl::<DirectHandleVectorTestUninitializedMinorGCTest>::new_direct_handle_vector_test_uninitialized_minor_gc_test())).0).release().cast())
    };
}

impl DirectHandleVectorTestUninitializedMinorGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMinorGCTestVtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub delete: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub set_up: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub tear_down: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub test_body: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest),
    pub setup: unsafe fn(*mut DirectHandleVectorTestUninitializedMinorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MINOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTestUninitializedMinorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandleVectorTestUninitializedMinorGCTestVtable {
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
pub struct DirectHandleVectorTestUninitializedMajorGCTest {
    pub base: TestWithIsolate,
}

rt::derives!(DirectHandleVectorTestUninitializedMajorGCTest, base: TestWithIsolate);

impl DirectHandleVectorTestUninitializedMajorGCTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let _vec = rt::scoped(<DirectHandleVector<string::String>>::new_isolate(self.i_isolate(), 10));
        self.invoke_major_gc(self.i_isolate());
    }
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_direct_handle_vector_test_uninitialized_major_gc_test_test_info() {
    *DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"DirectHandleVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"UninitializedMajorGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 482)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 482), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/direct-handles-unittest.cc".p(), 482), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDirectHandleVectorTestUninitializedMajorGCTest>(TestFactoryImpl::<DirectHandleVectorTestUninitializedMajorGCTest>::new_direct_handle_vector_test_uninitialized_major_gc_test())).0).release().cast())
    };
}

impl DirectHandleVectorTestUninitializedMajorGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTestUninitializedMajorGCTestVtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub delete: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub set_up: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub tear_down: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub test_body: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest),
    pub setup: unsafe fn(*mut DirectHandleVectorTestUninitializedMajorGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIRECT_HANDLE_VECTOR_TEST_UNINITIALIZED_MAJOR_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTestUninitializedMajorGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DirectHandleVectorTestUninitializedMajorGCTestVtable {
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
