// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/platform-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest,
    UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest,
    UniquePtrFatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_143_VALUE, SOURCE_LOCATION_IMPL_269_VALUE, SOURCE_LOCATION_IMPL_567_VALUE,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::expect_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    pub base: Test,
}

rt::derives!(FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest, base: Test);

impl FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let handler = FatalOutOfMemoryHandler::new();
        expect_death_if_supported!(
            handler.call(
                Ptr::to(&mut rt::scoped(string::new()).0),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_143_VALUE.p() })
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"handler()",
            c"../../test/unittests/heap/cppgc/platform-unittest.cc",
            16
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FatalOutOfMemoryHandlerDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultHandlerCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 14), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest>(TestFactoryImpl::<FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest>::new_fatal_out_of_memory_handler_death_test_default_handler_crashes_test())).0).release().cast())
    };
}

impl FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_DEFAULT_HANDLER_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest),
    pub setup:
        unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_DEFAULT_HANDLER_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestDefaultHandlerCrashesTestVtable {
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

pub const HEAP_NEEDLE: usize = 0x14;

pub unsafe fn custom_handler_plain(p0: *const string, p1: usize, p2: *mut HeapBase) {
    custom_handler(Ptr::new(p0), rt::same_bytes(p1), Ptr::new(p2))
}

pub unsafe fn custom_handler(p1: Ptr<string>, p2: SourceLocation, heap: Ptr<HeapBase>) -> ! {
    if heap == Ptr::new(HEAP_NEEDLE as *mut HeapBase) {
        rt::fatal!(v8_fatal, c"cust0m h4ndl3r with matching heap");
    }
    rt::fatal!(v8_fatal, c"cust0m h4ndl3r")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    pub base: Test,
}

rt::derives!(FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest, base: Test);

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let handler = FatalOutOfMemoryHandler::new();
        handler.set_custom_handler(Some(custom_handler_plain));
        expect_death_if_supported!(
            handler.call(
                Ptr::to(&mut rt::scoped(string::new()).0),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_567_VALUE.p() })
            ),
            c"cust0m h4ndl3r".p(),
            jump,
            c"handler()",
            c"../../test/unittests/heap/cppgc/platform-unittest.cc",
            36
        );
    }
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_fatal_out_of_memory_handler_death_test_custom_handler_crashes_test_test_info() {
    *FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FatalOutOfMemoryHandlerDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"CustomHandlerCrashes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 33), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest>(TestFactoryImpl::<FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest>::new_fatal_out_of_memory_handler_death_test_custom_handler_crashes_test())).0).release().cast())
    };
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest),
    pub setup:
        unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_CRASHES_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestCustomHandlerCrashesTestVtable {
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
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    pub base: Test,
}

rt::derives!(FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest, base: Test);

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let handler = FatalOutOfMemoryHandler::with_heap(Ptr::new(HEAP_NEEDLE as *mut HeapBase));
        handler.set_custom_handler(Some(custom_handler_plain));
        expect_death_if_supported!(
            handler.call(
                Ptr::to(&mut rt::scoped(string::new()).0),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_269_VALUE.p() })
            ),
            c"cust0m h4ndl3r with matching heap".p(),
            jump,
            c"handler()",
            c"../../test/unittests/heap/cppgc/platform-unittest.cc",
            42
        );
    }
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_fatal_out_of_memory_handler_death_test_custom_handler_with_heap_state_test_test_info() {
    *FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FatalOutOfMemoryHandlerDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"CustomHandlerWithHeapState".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 39)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 39), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/platform-unittest.cc".p(), 39), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest>(TestFactoryImpl::<FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest>::new_fatal_out_of_memory_handler_death_test_custom_handler_with_heap_state_test())).0).release().cast())
    };
}

impl FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable {
    pub destroy: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub delete: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub set_up: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub tear_down: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub test_body: unsafe fn(*mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest),
    pub setup: unsafe fn(
        *mut FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FATAL_OUT_OF_MEMORY_HANDLER_DEATH_TEST_CUSTOM_HANDLER_WITH_HEAP_STATE_TEST_VTABLE: rt::Const<(
    rt::VTable<FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FatalOutOfMemoryHandlerDeathTestCustomHandlerWithHeapStateTestVtable {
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
