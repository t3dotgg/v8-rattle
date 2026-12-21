// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-code-pointer-table-unittest.cc

use std::ptr;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::memory::{UniquePtrWasmCodePointerTableTestConcurrentSweepTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::common::globals::WasmCodePointer;
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::wasm::wasm_code_pointer_table::{
    WasmCodePointerTable, WasmCodePointerTableEntry, get_process_wide_wasm_code_pointer_table,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_code_pointer_table_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThread<FunctionType> {
    pub base: Thread,
    pub function: FunctionType,
    pub should_stop: AtomicBool,
}

rt::derives!([FunctionType: Copy] BackgroundThread<FunctionType>, base: Thread);

impl<FunctionType: Copy> BackgroundThread<FunctionType> {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn stop(&self) {
        self.should_stop.store(true, MEMORY_ORDER_SEQ_CST);
        self.join();
    }
}

impl BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure> {
    #[inline]
    pub unsafe fn construct(&self, function: WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BackgroundThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_THREAD_VTABLE));
        self.m().function = function;
        self.m().should_stop = AtomicBool::from_value(false);
    }

    #[inline]
    pub unsafe fn run(&self) {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.should_stop, MEMORY_ORDER_SEQ_CST) {
            self.function.call();
        }
    }
}

impl BackgroundThread<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2> {
    #[inline]
    pub unsafe fn construct(&self, function: WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"BackgroundThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(BACKGROUND_THREAD_2_VTABLE));
        self.m().function = function;
        self.m().should_stop = AtomicBool::from_value(false);
    }

    #[inline]
    pub unsafe fn run(&self) {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.should_stop, MEMORY_ORDER_SEQ_CST) {
            self.function.call();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackgroundThreadVtable<FunctionType> {
    pub destroy: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub delete: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub run: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub notify_started_and_dispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
    pub dispatch: unsafe fn(*mut BackgroundThread<FunctionType>),
}

impl<FunctionType: Copy> rt::Destroy for BackgroundThread<FunctionType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BackgroundThread<FunctionType>) { BackgroundThread::<FunctionType>::destroy(&*this) }
}

pub static BACKGROUND_THREAD_VTABLE: rt::Const<(
    rt::VTable<BackgroundThreadVtable<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundThreadVtable::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure> {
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

pub static BACKGROUND_THREAD_2_VTABLE: rt::Const<(
    rt::VTable<BackgroundThreadVtable<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackgroundThreadVtable::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2> {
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
pub struct WasmCodePointerTableTest {
    pub base: TestWithPlatform,
    pub code_pointer_table: Ptr<WasmCodePointerTable>,
    pub handles: vector<WasmCodePointer, allocator<WasmCodePointer>>,
}

rt::derives!(WasmCodePointerTableTest, base: TestWithPlatform);

impl WasmCodePointerTableTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_CODE_POINTER_TABLE_TEST_VTABLE));
        self.handles.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_CODE_POINTER_TABLE_TEST_VTABLE));
        self.m().code_pointer_table = get_process_wide_wasm_code_pointer_table();
        self.m().handles = vector::<WasmCodePointer, allocator<WasmCodePointer>>::new();
    }

    #[inline]
    pub unsafe fn set_up(&self) {}

    #[inline]
    pub unsafe fn tear_down(&self) {
        for handle in rt::values(self.handles.begin_mut().__i, self.handles.end_mut().__i) {
            self.code_pointer_table.free_entry(handle);
        }
        self.handles.clear();
    }

    #[inline]
    pub unsafe fn create_holey_segments(&self) {
        rt::scoped!(vector<WasmCodePointer, allocator<WasmCodePointer>>, to_free_handles = vector::<WasmCodePointer, allocator<WasmCodePointer>>::new());
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            self.handles.push_back_move(self.code_pointer_table.allocate_uninitialized_entry());
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            to_free_handles.push_back_move(self.code_pointer_table.allocate_uninitialized_entry());
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            self.handles.push_back_move(self.code_pointer_table.allocate_uninitialized_entry());
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT {
            to_free_handles.push_back_move(self.code_pointer_table.allocate_uninitialized_entry());
        }
        for _ in 0..3 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT + 1337 {
            self.handles.push_back_move(self.code_pointer_table.allocate_uninitialized_entry());
        }
        for to_free_handle in rt::values(to_free_handles.begin_mut().__i, to_free_handles.end_mut().__i) {
            self.code_pointer_table.free_entry(to_free_handle);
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
        type_info: ptr::null(),
        slots: WasmCodePointerTableTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTest {
    pub base: WasmCodePointerTableTest,
}

rt::derives!(WasmCodePointerTableTestConcurrentSweepTest, base: WasmCodePointerTableTest);

impl WasmCodePointerTableTestConcurrentSweepTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            sweep_thread1 = BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure>::construct(
                WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure { this_: self.p() }
            )
        );
        rt::object!(
            sweep_thread2 = BackgroundThread::<WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2>::construct(
                WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 { this_: self.p() }
            )
        );
        self.create_holey_segments();
        sweep_thread1.start_synchronously();
        sweep_thread2.start_synchronously();
        self.create_holey_segments();
        sweep_thread1.stop();
        sweep_thread2.stop();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmCodePointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConcurrentSweep".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 92)).0), get_type_id_wasm_code_pointer_table_test(), SuiteApiResolver::<WasmCodePointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".p(), 92), SuiteApiResolver::<WasmCodePointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-code-pointer-table-unittest.cc".p(), 92), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmCodePointerTableTestConcurrentSweepTest>(TestFactoryImpl::<WasmCodePointerTableTestConcurrentSweepTest>::new_wasm_code_pointer_table_test_concurrent_sweep_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure {
    pub this_: Ptr<WasmCodePointerTableTestConcurrentSweepTest>,
}

impl WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_
            .code_pointer_table
            .sweep_segments(2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 {
    pub this_: Ptr<WasmCodePointerTableTestConcurrentSweepTest>,
}

impl WasmCodePointerTableTestConcurrentSweepTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_
            .code_pointer_table
            .sweep_segments(2 * SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT);
    }
}

impl WasmCodePointerTableTestConcurrentSweepTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmCodePointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_CODE_POINTER_TABLE_TEST_CONCURRENT_SWEEP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmCodePointerTableTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmCodePointerTableTestConcurrentSweepTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut WasmCodePointerTableTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut WasmCodePointerTableTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
