// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-pointer-table-unittest.cc

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_920d};
use crate::lib::__vector::vector::vector_WasmCodePointer;
use crate::lib::string::basic_string;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::wasm::wasm_code_pointer_table::{
    GetProcessWideWasmCodePointerTable, WasmCodePointerTable, WasmCodePointerTableEntry,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmCodePointerTableTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread<FunctionType> {
    pub base: Thread,
    pub function_: FunctionType,
    pub should_stop_: __Cr_atomic_d82f7<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread_vtable<FunctionType> {
    pub destroy: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub delete: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub Run: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub NotifyStartedAndDispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub Dispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
}

impl rt::Destroy for BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>) {
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::local_dtor_e5e3a(this)
    }
}

pub static local_BackgroundThread_Lambda_VTABLE_ce6c2: rt::Const<(
    rt::VTable<BackgroundThread_vtable<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundThread_vtable::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94> {
        destroy: BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::local_dtor_e5e3a,
        delete: |p0| unsafe {
            BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::local_dtor_e5e3a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::local_Run_f98b8,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94> {
    #[inline]
    pub unsafe fn local_dtor_e5e3a(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn local_ctor_Lambda_b0537(
        this: *mut Self,
        function: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const local_BackgroundThread_Lambda_VTABLE_ce6c2.0.0.slots as *const rt::Table;
        (*this).function_ = function;
        (*this).should_stop_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
    }

    #[inline]
    pub unsafe fn local_Run_f98b8(this: *mut Self) {
        while !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).should_stop_.base,
            memory_order_seq_cst,
        ) {
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94::call(&raw const (*this).function_);
        }
    }
}

impl rt::Destroy for BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>) {
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::local_dtor_2b264(this)
    }
}

pub static local_BackgroundThread_Lambda_VTABLE_fd1f1: rt::Const<(
    rt::VTable<BackgroundThread_vtable<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundThread_vtable::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96> {
        destroy: BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::local_dtor_2b264,
        delete: |p0| unsafe {
            BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::local_dtor_2b264(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::local_Run_7d57b,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96> {
    #[inline]
    pub unsafe fn local_dtor_2b264(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn local_ctor_Lambda_32988(
        this: *mut Self,
        function: WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const local_BackgroundThread_Lambda_VTABLE_fd1f1.0.0.slots as *const rt::Table;
        (*this).function_ = function;
        (*this).should_stop_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
    }

    #[inline]
    pub unsafe fn local_Run_7d57b(this: *mut Self) {
        while !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).should_stop_.base,
            memory_order_seq_cst,
        ) {
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96::call(&raw const (*this).function_);
        }
    }
}

impl<FunctionType: Copy> BackgroundThread<FunctionType> {
    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).should_stop_.base, true, memory_order_seq_cst);
        Thread::Join(this as *mut Thread);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest {
    pub base: WithDefaultPlatformMixin<Test>,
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
        vector_WasmCodePointer::__Cr_dtor_6810b(&raw mut (*this).handles_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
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
        vector_WasmCodePointer::__Cr_clear_b473f(&raw mut (*this).handles_);
    }

    #[inline]
    pub unsafe fn CreateHoleySegments(this: *mut Self) {
        let mut to_free_handles = vector_WasmCodePointer::new();
        let _to_free_handles = rt::guard(&raw mut to_free_handles);
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b + 1337
        {
            vector_WasmCodePointer::__Cr_push_back_T_780bf(
                &raw mut (*this).handles_,
                WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b {
            vector_WasmCodePointer::__Cr_push_back_T_780bf(
                &raw mut to_free_handles,
                WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b + 1337
        {
            vector_WasmCodePointer::__Cr_push_back_T_780bf(
                &raw mut (*this).handles_,
                WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b {
            vector_WasmCodePointer::__Cr_push_back_T_780bf(
                &raw mut to_free_handles,
                WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b + 1337
        {
            vector_WasmCodePointer::__Cr_push_back_T_780bf(
                &raw mut (*this).handles_,
                WasmCodePointerTable::AllocateUninitializedEntry((*this).code_pointer_table_),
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
        rt::local!(sweep_thread1, BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>);
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::local_ctor_Lambda_b0537(
            sweep_thread1,
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94 { this_: this },
        );
        let _sweep_thread1 = rt::guard(sweep_thread1);
        rt::local!(sweep_thread2, BackgroundThread<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>);
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::local_ctor_Lambda_32988(
            sweep_thread2,
            WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96 { this_: this },
        );
        let _sweep_thread2 = rt::guard(sweep_thread2);
        WasmCodePointerTableTest::CreateHoleySegments(this as *mut WasmCodePointerTableTest);
        Thread::StartSynchronously(sweep_thread1 as *mut Thread);
        Thread::StartSynchronously(sweep_thread2 as *mut Thread);
        WasmCodePointerTableTest::CreateHoleySegments(this as *mut WasmCodePointerTableTest);
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_94>::Stop(sweep_thread1);
        BackgroundThread::<WasmCodePointerTableTest_ConcurrentSweep_Test_TestBody_Lambda_96>::Stop(sweep_thread2);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_920d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmCodePointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentSweep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmCodePointerTableTest(),
            SuiteApiResolver::<WasmCodePointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<WasmCodePointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_920d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmCodePointerTableTest_ConcurrentSweep_Test>>(
                    TestFactoryImpl::<WasmCodePointerTableTest_ConcurrentSweep_Test>::internal_new_4ab26(),
                );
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
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b,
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
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::internal_kEntriesPerSegment_57b1b,
        );
    }
}
