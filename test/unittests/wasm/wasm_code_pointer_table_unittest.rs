// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-pointer-table-unittest.cc

use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::memory::{UniquePtrWasmCodePointerTableTestConcurrentSweepTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmCodePointer;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::wasm::wasm_code_pointer_table::{
    WasmCodePointerTable, WasmCodePointerTableEntry, get_process_wide_wasm_code_pointer_table,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_code_pointer_table_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread<FunctionType> {
    pub base: Thread,
    pub function: FunctionType,
    pub should_stop: atomic<bool, AtomicBaseBool>,
}

impl BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, function: WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BACKGROUND_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).function = function;
        (*this).should_stop = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while !AtomicBaseBool::load(&raw const (*this).should_stop.base, MEMORY_ORDER_SEQ_CST) {
            WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure::call(&raw const (*this).function);
        }
    }
}

impl BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, function: WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"BackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const BACKGROUND_THREAD_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).function = function;
        (*this).should_stop = atomic::<bool, AtomicBaseBool>::from_d(false);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while !AtomicBaseBool::load(&raw const (*this).should_stop.base, MEMORY_ORDER_SEQ_CST) {
            WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2::call(&raw const (*this).function);
        }
    }
}

impl<FunctionType: Copy> BackgroundThread<FunctionType> {
    #[inline]
    pub unsafe fn stop(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).should_stop.base, true, MEMORY_ORDER_SEQ_CST);
        Thread::join(this as *mut Thread);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread_2<FunctionType> {
    pub destroy: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub delete: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub run: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub dispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
}

impl rt::Destroy for BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>) {
        BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::destroy(this)
    }
}

pub static BACKGROUND_THREAD_VTABLE: rt::Const<(
    rt::VTable<BackgroundThread_2<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundThread_2::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure> {
        destroy: BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::destroy,
        delete: |p0| unsafe {
            BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

impl rt::Destroy for BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>) {
        BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::destroy(this)
    }
}

pub static BACKGROUND_THREAD_2_VTABLE: rt::Const<(
    rt::VTable<BackgroundThread_2<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackgroundThread_2::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2> {
        destroy: BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::destroy,
        delete: |p0| unsafe {
            BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
    pub code_pointer_table: *mut WasmCodePointerTable,
    pub handles: VectorWasmCodePointer,
}

impl WasmCodePointerTableTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WASM_CODE_POINTER_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        VectorWasmCodePointer::destroy(&raw mut (*this).handles);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WASM_CODE_POINTER_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).code_pointer_table = get_process_wide_wasm_code_pointer_table();
        (*this).handles = VectorWasmCodePointer::new();
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {}

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        for handle in rt::values(
            VectorWasmCodePointer::begin(&raw mut (*this).handles).__i,
            VectorWasmCodePointer::end(&raw mut (*this).handles).__i,
        ) {
            WasmCodePointerTable::free_entry((*this).code_pointer_table, handle);
        }
        VectorWasmCodePointer::clear(&raw mut (*this).handles);
    }

    #[inline]
    pub unsafe fn create_holey_segments(this: *mut Self) {
        rt::scoped!(VectorWasmCodePointer, to_free_handles = VectorWasmCodePointer::new());
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            VectorWasmCodePointer::push_back_move_move(
                &raw mut (*this).handles,
                WasmCodePointerTable::allocate_uninitialized_entry((*this).code_pointer_table),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            VectorWasmCodePointer::push_back_move_move(
                &raw mut to_free_handles,
                WasmCodePointerTable::allocate_uninitialized_entry((*this).code_pointer_table),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            VectorWasmCodePointer::push_back_move_move(
                &raw mut (*this).handles,
                WasmCodePointerTable::allocate_uninitialized_entry((*this).code_pointer_table),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            VectorWasmCodePointer::push_back_move_move(
                &raw mut to_free_handles,
                WasmCodePointerTable::allocate_uninitialized_entry((*this).code_pointer_table),
            );
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            VectorWasmCodePointer::push_back_move_move(
                &raw mut (*this).handles,
                WasmCodePointerTable::allocate_uninitialized_entry((*this).code_pointer_table),
            );
        }
        for to_free_handle in rt::values(
            VectorWasmCodePointer::begin(&raw mut to_free_handles).__i,
            VectorWasmCodePointer::end(&raw mut to_free_handles).__i,
        ) {
            WasmCodePointerTable::free_entry((*this).code_pointer_table, to_free_handle);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestVtable {
    pub destroy: unsafe fn(*mut WasmCodePointerTableTest),
    pub delete: unsafe fn(*mut WasmCodePointerTableTest),
    pub set_up: unsafe fn(*mut WasmCodePointerTableTest),
    pub tear_down: unsafe fn(*mut WasmCodePointerTableTest),
    pub test_body: unsafe fn(*mut WasmCodePointerTableTest),
    pub setup: unsafe fn(*mut WasmCodePointerTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CODE_POINTER_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<WasmCodePointerTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmCodePointerTableTestVtable {
            destroy: WasmCodePointerTableTest::destroy,
            delete: |p0| unsafe {
                WasmCodePointerTableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: WasmCodePointerTableTest::set_up,
            tear_down: WasmCodePointerTableTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTest {
    pub base: WasmCodePointerTableTest,
}

impl WasmCodePointerTableTestConcurrentSweepTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            sweep_thread1 = BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::construct(
                WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure { this_: this }
            )
        );
        rt::object!(
            sweep_thread2 = BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::construct(
                WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 { this_: this }
            )
        );
        WasmCodePointerTableTest::create_holey_segments(this as *mut WasmCodePointerTableTest);
        Thread::start_synchronously(sweep_thread1 as *mut Thread);
        Thread::start_synchronously(sweep_thread2 as *mut Thread);
        WasmCodePointerTableTest::create_holey_segments(this as *mut WasmCodePointerTableTest);
        BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::stop(sweep_thread1);
        BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::stop(sweep_thread2);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmCodePointerTableTestConcurrentSweepTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmCodePointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConcurrentSweep".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_code_pointer_table_test(),
            SuiteApiResolver::<WasmCodePointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<WasmCodePointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrWasmCodePointerTableTestConcurrentSweepTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmCodePointerTableTestConcurrentSweepTest>>(TestFactoryImplVtable::<WasmCodePointerTableTestConcurrentSweepTest>::new_wasm_code_pointer_table_test_concurrent_sweep_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure {
    pub this_: *mut WasmCodePointerTableTestConcurrentSweepTest,
}

impl WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WasmCodePointerTable::sweep_segments(
            (*(*this).this_).base.code_pointer_table,
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 {
    pub this_: *mut WasmCodePointerTableTestConcurrentSweepTest,
}

impl WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        WasmCodePointerTable::sweep_segments(
            (*(*this).this_).base.code_pointer_table,
            2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT,
        );
    }
}

impl WasmCodePointerTableTestConcurrentSweepTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmCodePointerTableTest::construct(this as *mut WasmCodePointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_CODE_POINTER_TABLE_TEST_CONCURRENT_SWEEP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmCodePointerTableTest::destroy(this as *mut WasmCodePointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTestVtable {
    pub destroy: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest),
    pub delete: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest),
    pub set_up: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest),
    pub tear_down: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest),
    pub test_body: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest),
    pub setup: unsafe fn(*mut WasmCodePointerTableTestConcurrentSweepTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_CODE_POINTER_TABLE_TEST_CONCURRENT_SWEEP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmCodePointerTableTestConcurrentSweepTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmCodePointerTableTestConcurrentSweepTestVtable {
        destroy: WasmCodePointerTableTestConcurrentSweepTest::destroy,
        delete: |p0| unsafe {
            WasmCodePointerTableTestConcurrentSweepTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { WasmCodePointerTableTest::set_up(p0 as *mut WasmCodePointerTableTest) },
        tear_down: |p0| unsafe { WasmCodePointerTableTest::tear_down(p0 as *mut WasmCodePointerTableTest) },
        test_body: WasmCodePointerTableTestConcurrentSweepTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
