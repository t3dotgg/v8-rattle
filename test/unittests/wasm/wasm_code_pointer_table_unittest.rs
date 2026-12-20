// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-pointer-table-unittest.cc

use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::sandbox::segmented_table::SegmentedTable_b8f1;
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_ceba, unique_ptr_920d};
use crate::test_::unittests::copies::lib::__vector::vector::vector_WasmCodePointer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmCodePointerTableTest, SuiteApiResolver_WasmCodePointerTableTest,
};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_BackgroundThread_Lambda_47ed1 {
    pub base: Thread,
    pub function_: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94,
    pub should_stop_: atomic_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_BackgroundThread_Lambda_vtable_76785 {
    pub destroy: unsafe fn(*mut local_BackgroundThread_Lambda_47ed1),
    pub delete: unsafe fn(*mut local_BackgroundThread_Lambda_47ed1),
    pub Run: unsafe fn(*mut local_BackgroundThread_Lambda_47ed1),
    pub NotifyStartedAndDispatch: unsafe fn(*mut local_BackgroundThread_Lambda_47ed1),
    pub Dispatch: unsafe fn(*mut local_BackgroundThread_Lambda_47ed1),
}

impl rt::Destroy for local_BackgroundThread_Lambda_47ed1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut local_BackgroundThread_Lambda_47ed1) {
        local_BackgroundThread_Lambda_47ed1::dtor(this)
    }
}

pub static local_BackgroundThread_Lambda_VTABLE_ce6c2: rt::Const<(
    rt::VTable<local_BackgroundThread_Lambda_vtable_76785>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: local_BackgroundThread_Lambda_vtable_76785 {
        destroy: local_BackgroundThread_Lambda_47ed1::dtor,
        delete: |p0| unsafe {
            local_BackgroundThread_Lambda_47ed1::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: local_BackgroundThread_Lambda_47ed1::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl local_BackgroundThread_Lambda_47ed1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_BackgroundThread_Lambda_6b74f {
    pub base: Thread,
    pub function_: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96,
    pub should_stop_: atomic_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_BackgroundThread_Lambda_vtable_0db7c {
    pub destroy: unsafe fn(*mut local_BackgroundThread_Lambda_6b74f),
    pub delete: unsafe fn(*mut local_BackgroundThread_Lambda_6b74f),
    pub Run: unsafe fn(*mut local_BackgroundThread_Lambda_6b74f),
    pub NotifyStartedAndDispatch: unsafe fn(*mut local_BackgroundThread_Lambda_6b74f),
    pub Dispatch: unsafe fn(*mut local_BackgroundThread_Lambda_6b74f),
}

impl rt::Destroy for local_BackgroundThread_Lambda_6b74f {
    #[inline(always)]
    unsafe fn destroy(this: *mut local_BackgroundThread_Lambda_6b74f) {
        local_BackgroundThread_Lambda_6b74f::dtor(this)
    }
}

pub static local_BackgroundThread_Lambda_VTABLE_fd1f1: rt::Const<(
    rt::VTable<local_BackgroundThread_Lambda_vtable_0db7c>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: local_BackgroundThread_Lambda_vtable_0db7c {
        destroy: local_BackgroundThread_Lambda_6b74f::dtor,
        delete: |p0| unsafe {
            local_BackgroundThread_Lambda_6b74f::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: local_BackgroundThread_Lambda_6b74f::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl local_BackgroundThread_Lambda_6b74f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }
}

impl local_BackgroundThread_Lambda_47ed1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, function: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const local_BackgroundThread_Lambda_VTABLE_ce6c2.0.0.slots as *const rt::Table;
        (*this).function_ = function;
        (*this).should_stop_ = atomic_bool::new_bool(false);
    }
}

impl local_BackgroundThread_Lambda_6b74f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, function: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const local_BackgroundThread_Lambda_VTABLE_fd1f1.0.0.slots as *const rt::Table;
        (*this).function_ = function;
        (*this).should_stop_ = atomic_bool::new_bool(false);
    }
}

impl local_BackgroundThread_Lambda_47ed1 {
    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).should_stop_.base, true, memory_order_seq_cst);
        Thread::Join(this as *mut Thread);
    }
}

impl local_BackgroundThread_Lambda_6b74f {
    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        __atomic_base_bool_0::store(&raw mut (*this).should_stop_.base, true, memory_order_seq_cst);
        Thread::Join(this as *mut Thread);
    }
}

impl local_BackgroundThread_Lambda_47ed1 {
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while !__atomic_base_bool_0::load(&raw const (*this).should_stop_.base, memory_order_seq_cst) {
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94::call(&raw const (*this).function_);
        }
    }
}

impl local_BackgroundThread_Lambda_6b74f {
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while !__atomic_base_bool_0::load(&raw const (*this).should_stop_.base, memory_order_seq_cst) {
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96::call(&raw const (*this).function_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest {
    pub base: TestWithPlatform,
    pub code_pointer_table_: *mut WasmCodePointerTable,
    pub handles_: vector_WasmCodePointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest_vtable {
    pub destroy: unsafe fn(*mut WasmCodePointerTableTest),
    pub delete: unsafe fn(*mut WasmCodePointerTableTest),
    pub SetUp: unsafe fn(*mut WasmCodePointerTableTest),
    pub TearDown: unsafe fn(*mut WasmCodePointerTableTest),
    pub TestBody: unsafe fn(*mut WasmCodePointerTableTest),
    pub Setup: unsafe fn(*mut WasmCodePointerTableTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCodePointerTableTest_VTABLE: rt::Const<(rt::VTable<WasmCodePointerTableTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCodePointerTableTest_vtable {
            destroy: WasmCodePointerTableTest::dtor,
            delete: |p0| unsafe {
                WasmCodePointerTableTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: WasmCodePointerTableTest::SetUp,
            TearDown: WasmCodePointerTableTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmCodePointerTableTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WasmCodePointerTableTest_VTABLE.0.0.slots as *const rt::Table;
        vector_WasmCodePointer::dtor(&raw mut (*this).handles_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WasmCodePointerTableTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_pointer_table_ = GetProcessWideWasmCodePointerTable();
        (*this).handles_ = vector_WasmCodePointer::new();
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {}

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        for handle in rt::values(
            vector_WasmCodePointer::begin(&raw mut (*this).handles_).__i_,
            vector_WasmCodePointer::end(&raw mut (*this).handles_).__i_,
        ) {
            WasmCodePointerTable::FreeEntry((*this).code_pointer_table_, handle);
        }
        vector_WasmCodePointer::clear(&raw mut (*this).handles_);
    }

    #[inline]
    pub unsafe fn CreateHoleySegments(this: *mut Self) {
        let mut to_free_handles = vector_WasmCodePointer::new();
        let _to_free_handles = rt::guard(&raw mut to_free_handles);
        for _ in 0..3 * SegmentedTable_b8f1::kEntriesPerSegment + 1337 {
            vector_WasmCodePointer::push_back(
                &raw mut (*this).handles_,
                &mut WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable_b8f1::kEntriesPerSegment {
            vector_WasmCodePointer::push_back(
                &raw mut to_free_handles,
                &mut WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable_b8f1::kEntriesPerSegment + 1337 {
            vector_WasmCodePointer::push_back(
                &raw mut (*this).handles_,
                &mut WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable_b8f1::kEntriesPerSegment {
            vector_WasmCodePointer::push_back(
                &raw mut to_free_handles,
                &mut WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable_b8f1::kEntriesPerSegment + 1337 {
            vector_WasmCodePointer::push_back(
                &raw mut (*this).handles_,
                &mut WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for to_free_handle in rt::values(
            vector_WasmCodePointer::begin(&raw mut to_free_handles).__i_,
            vector_WasmCodePointer::end(&raw mut to_free_handles).__i_,
        ) {
            WasmCodePointerTable::FreeEntry((*this).code_pointer_table_, to_free_handle);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest_ConcurrentSweep_Test {
    pub base: WasmCodePointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest_ConcurrentSweep_Test_vtable {
    pub destroy: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test),
    pub delete: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test),
    pub SetUp: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test),
    pub TearDown: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test),
    pub TestBody: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test),
    pub Setup: unsafe fn(*mut WasmCodePointerTableTest_ConcurrentSweep_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmCodePointerTableTest_ConcurrentSweep_Test_VTABLE: rt::Const<(
    rt::VTable<WasmCodePointerTableTest_ConcurrentSweep_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodePointerTableTest_ConcurrentSweep_Test_vtable {
        destroy: WasmCodePointerTableTest_ConcurrentSweep_Test::dtor,
        delete: |p0| unsafe {
            WasmCodePointerTableTest_ConcurrentSweep_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { WasmCodePointerTableTest::SetUp(p0 as *mut WasmCodePointerTableTest) },
        TearDown: |p0| unsafe { WasmCodePointerTableTest::TearDown(p0 as *mut WasmCodePointerTableTest) },
        TestBody: WasmCodePointerTableTest_ConcurrentSweep_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmCodePointerTableTest_ConcurrentSweep_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(sweep_thread1, local_BackgroundThread_Lambda_47ed1);
        local_BackgroundThread_Lambda_47ed1::ctor(
            sweep_thread1,
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94 { this_: this },
        );
        let _sweep_thread1 = rt::guard(sweep_thread1);
        rt::large!(sweep_thread2, local_BackgroundThread_Lambda_6b74f);
        local_BackgroundThread_Lambda_6b74f::ctor(
            sweep_thread2,
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96 { this_: this },
        );
        let _sweep_thread2 = rt::guard(sweep_thread2);
        WasmCodePointerTableTest::CreateHoleySegments(this as *mut WasmCodePointerTableTest);
        Thread::StartSynchronously(sweep_thread1 as *mut Thread);
        Thread::StartSynchronously(sweep_thread2 as *mut Thread);
        WasmCodePointerTableTest::CreateHoleySegments(this as *mut WasmCodePointerTableTest);
        local_BackgroundThread_Lambda_47ed1::Stop(sweep_thread1);
        local_BackgroundThread_Lambda_6b74f::Stop(sweep_thread2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmCodePointerTableTest::ctor(this as *mut WasmCodePointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmCodePointerTableTest_ConcurrentSweep_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmCodePointerTableTest_ConcurrentSweep_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmCodePointerTableTest_ConcurrentSweep_Test_test_info_() {
    *WasmCodePointerTableTest_ConcurrentSweep_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_920d);
        string::ctor_0(t_1.p(), c"WasmCodePointerTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentSweep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmCodePointerTableTest(),
            SuiteApiResolver_WasmCodePointerTableTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_WasmCodePointerTableTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_920d::release({
                *t_4.p() = make_unique_ceba();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmCodePointerTableTest_ConcurrentSweep_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmCodePointerTableTest::dtor(this as *mut WasmCodePointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94 {
    pub this_: *mut WasmCodePointerTableTest_ConcurrentSweep_Test,
}

impl WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WasmCodePointerTable::SweepSegments(
            (*(*this).this_).base.code_pointer_table_,
            2 * SegmentedTable_b8f1::kEntriesPerSegment,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96 {
    pub this_: *mut WasmCodePointerTableTest_ConcurrentSweep_Test,
}

impl WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WasmCodePointerTable::SweepSegments(
            (*(*this).this_).base.code_pointer_table_,
            2 * SegmentedTable_b8f1::kEntriesPerSegment,
        );
    }
}
