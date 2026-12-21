// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/liveness-broker-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected;
use crate::lib::memory::{
    UniquePtrLivenessBrokerTestIsHeapObjectAliveForConstPointerTest,
    UniquePtrLivenessBrokerTestIsHeapObjectAliveNullptrTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_supporting_allocation_only;
use crate::test_::unittests::heap::cppgc::tests::TestSupportingAllocationOnly;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    pub base: TestSupportingAllocationOnly,
}

rt::derives!(LivenessBrokerTestIsHeapObjectAliveForConstPointerTest, base: TestSupportingAllocationOnly);

impl LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    pub unsafe fn test_body(&self) {
        // Regression test: http://crbug.com/661363.
        let object = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let header = HeapObjectHeader::from_object_mut(object.cast());
        let broker = LivenessBrokerFactory::create();
        expect_true!(
            header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc",
            c"header.TryMarkAtomic()",
            32
        );
        expect_true!(
            broker.is_heap_object_alive(object),
            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc",
            c"broker.IsHeapObjectAlive(object)",
            33
        );
        let const_object = object;
        expect_true_2!(
            broker.is_heap_object_alive(const_object),
            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc",
            c"broker.IsHeapObjectAlive(const_object)",
            35
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LivenessBrokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsHeapObjectAliveForConstPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_test_supporting_allocation_only(), SuiteApiResolver::<TestSupportingAllocationOnly>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), 27), SuiteApiResolver::<TestSupportingAllocationOnly>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLivenessBrokerTestIsHeapObjectAliveForConstPointerTest>(TestFactoryImpl::<LivenessBrokerTestIsHeapObjectAliveForConstPointerTest>::new_liveness_broker_test_is_heap_object_alive_for_const_pointer_test())).0).release().cast())
    };
}

impl LivenessBrokerTestIsHeapObjectAliveForConstPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_FOR_CONST_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub delete: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub set_up: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub tear_down: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub test_body: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest),
    pub setup:
        unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveForConstPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_FOR_CONST_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LivenessBrokerTestIsHeapObjectAliveForConstPointerTestVtable {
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
pub struct LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    pub base: TestSupportingAllocationOnly,
}

rt::derives!(LivenessBrokerTestIsHeapObjectAliveNullptrTest, base: TestSupportingAllocationOnly);

impl LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    pub unsafe fn test_body(&self) {
        let object: Ptr<GCed> = Ptr::null();
        let broker = LivenessBrokerFactory::create();
        expect_true_2!(
            broker.is_heap_object_alive(object),
            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc",
            c"broker.IsHeapObjectAlive(object)",
            41
        );
    }
}

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liveness_broker_test_is_heap_object_alive_nullptr_test_test_info() {
    *LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LivenessBrokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsHeapObjectAliveNullptr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 38)).0), get_type_id_test_supporting_allocation_only(), SuiteApiResolver::<TestSupportingAllocationOnly>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), 38), SuiteApiResolver::<TestSupportingAllocationOnly>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".p(), 38), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLivenessBrokerTestIsHeapObjectAliveNullptrTest>(TestFactoryImpl::<LivenessBrokerTestIsHeapObjectAliveNullptrTest>::new_liveness_broker_test_is_heap_object_alive_nullptr_test())).0).release().cast())
    };
}

impl LivenessBrokerTestIsHeapObjectAliveNullptrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub delete: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub set_up: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub tear_down: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub test_body: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest),
    pub setup: unsafe fn(*mut LivenessBrokerTestIsHeapObjectAliveNullptrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIVENESS_BROKER_TEST_IS_HEAP_OBJECT_ALIVE_NULLPTR_TEST_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LivenessBrokerTestIsHeapObjectAliveNullptrTestVtable {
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
