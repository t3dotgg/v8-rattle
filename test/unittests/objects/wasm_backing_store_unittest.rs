// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/wasm-backing-store-unittest.cc

use std::ptr;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{
    UniquePtrBackingStoreTestCopyWasmMemoryTest, UniquePtrBackingStoreTestGrowSharedWasmMemoryInPlaceTest,
    UniquePtrBackingStoreTestGrowWasmMemoryInPlaceNegTest, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceTest,
    UniquePtrBackingStoreTestRacyGrowWasmMemoryInPlaceTest, allocator, default_delete, make_unique, shared_ptr,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_5, check_eq, check_ge, check_le};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::backing_store::{BackingStore, GrowMode, WasmMemoryFlag};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_backing_store_test;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(BackingStoreTest, base: InternalTestWithIsolate);

impl BackingStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACKING_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTest),
    pub delete: unsafe fn(*mut BackingStoreTest),
    pub set_up: unsafe fn(*mut BackingStoreTest),
    pub tear_down: unsafe fn(*mut BackingStoreTest),
    pub test_body: unsafe fn(*mut BackingStoreTest),
    pub setup: unsafe fn(*mut BackingStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_VTABLE: rt::Const<(rt::VTable<BackingStoreTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

rt::derives!(BackingStoreTestGrowWasmMemoryInPlaceTest, base: BackingStoreTest);

impl BackingStoreTestGrowWasmMemoryInPlaceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(self.isolate(), 1, 2, WasmMemoryFlag::WasmMemory32, SharedFlag::new(false)));
        check_5!(backing_store, c"backing_store");
        expect_true!(
            backing_store.is_wasm_memory(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"backing_store->is_wasm_memory()",
            21
        );
        expect_eq!(
            Ptr::to(&mut (1 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"1 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            22
        );
        expect_eq!(
            Ptr::to(&mut (2 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_capacity()),
            usize,
            usize,
            c"2 * wasm::kWasmPageSize",
            c"backing_store->byte_capacity()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            23
        );
        let result = backing_store.grow_wasm_memory_in_place(self.isolate(), 1, 2, GrowMode::GrowBy);
        expect_true!(
            result.has_value(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"result.has_value()",
            27
        );
        expect_eq!(
            result.value_mut(),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"result.value()",
            c"1u",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            28
        );
        expect_eq_2!(
            Ptr::to(&mut (2 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"2 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            29
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowWasmMemoryInPlace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_backing_store_test(), SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 17), SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceTest>(TestFactoryImpl::<BackingStoreTestGrowWasmMemoryInPlaceTest>::new_backing_store_test_grow_wasm_memory_in_place_test())).0).release().cast())
    };
}

impl BackingStoreTestGrowWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestGrowWasmMemoryInPlaceTestVtable {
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
pub struct BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    pub base: BackingStoreTest,
}

rt::derives!(BackingStoreTestGrowWasmMemoryInPlaceNegTest, base: BackingStoreTest);

impl BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(self.isolate(), 1, 2, WasmMemoryFlag::WasmMemory32, SharedFlag::new(false)));
        check_5!(backing_store, c"backing_store");
        expect_true!(
            backing_store.is_wasm_memory(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"backing_store->is_wasm_memory()",
            36
        );
        expect_eq!(
            Ptr::to(&mut (1 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"1 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            37
        );
        expect_eq!(
            Ptr::to(&mut (2 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_capacity()),
            usize,
            usize,
            c"2 * wasm::kWasmPageSize",
            c"backing_store->byte_capacity()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            38
        );
        let result = backing_store.grow_wasm_memory_in_place(self.isolate(), 2, 2, GrowMode::GrowBy);
        expect_false!(
            result.has_value(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"result.has_value()",
            42
        );
        expect_eq_2!(
            Ptr::to(&mut (1 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"1 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            43
        );
    }
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_grow_wasm_memory_in_place_neg_test_test_info() {
    *BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowWasmMemoryInPlace_neg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_type_id_backing_store_test(), SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 32), SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceNegTest>(TestFactoryImpl::<BackingStoreTestGrowWasmMemoryInPlaceNegTest>::new_backing_store_test_grow_wasm_memory_in_place_neg_test())).0).release().cast())
    };
}

impl BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable {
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
pub struct BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

rt::derives!(BackingStoreTestGrowSharedWasmMemoryInPlaceTest, base: BackingStoreTest);

impl BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = BackingStore::allocate_wasm_memory(self.isolate(), 2, 3, WasmMemoryFlag::WasmMemory32, SharedFlag::new(true)));
        check_5!(backing_store, c"backing_store");
        expect_true!(
            backing_store.is_wasm_memory(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"backing_store->is_wasm_memory()",
            50
        );
        expect_eq!(
            Ptr::to(&mut (2 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"2 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            51
        );
        expect_eq!(
            Ptr::to(&mut (3 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_capacity()),
            usize,
            usize,
            c"3 * wasm::kWasmPageSize",
            c"backing_store->byte_capacity()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            52
        );
        let result = backing_store.grow_wasm_memory_in_place(self.isolate(), 1, 3, GrowMode::GrowBy);
        expect_true!(
            result.has_value(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"result.has_value()",
            56
        );
        expect_eq!(
            result.value_mut(),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"result.value()",
            c"2u",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            57
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"3 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            58
        );
    }
}

pub static BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_grow_shared_wasm_memory_in_place_test_test_info() {
    *BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowSharedWasmMemoryInPlace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_backing_store_test(), SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 46), SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackingStoreTestGrowSharedWasmMemoryInPlaceTest>(TestFactoryImpl::<BackingStoreTestGrowSharedWasmMemoryInPlaceTest>::new_backing_store_test_grow_shared_wasm_memory_in_place_test())).0).release().cast())
    };
}

impl BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable {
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
pub struct BackingStoreTestCopyWasmMemoryTest {
    pub base: BackingStoreTest,
}

rt::derives!(BackingStoreTestCopyWasmMemoryTest, base: BackingStoreTest);

impl BackingStoreTestCopyWasmMemoryTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, bs1 = BackingStore::allocate_wasm_memory(self.isolate(), 1, 2, WasmMemoryFlag::WasmMemory32, SharedFlag::new(false)));
        check_5!(bs1, c"bs1");
        expect_true!(
            bs1.is_wasm_memory(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"bs1->is_wasm_memory()",
            65
        );
        expect_eq!(
            Ptr::to(&mut (1 * WASM_PAGE_SIZE)),
            Ptr::to(&mut bs1.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"1 * wasm::kWasmPageSize",
            c"bs1->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            66
        );
        expect_eq!(
            Ptr::to(&mut (2 * WASM_PAGE_SIZE)),
            Ptr::to(&mut bs1.byte_capacity()),
            usize,
            usize,
            c"2 * wasm::kWasmPageSize",
            c"bs1->byte_capacity()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            67
        );
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, bs2 = bs1.copy_wasm_memory(self.isolate(), 3, 3, WasmMemoryFlag::WasmMemory32));
        expect_true!(
            bs2.is_wasm_memory(),
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            c"bs2->is_wasm_memory()",
            71
        );
        expect_eq!(
            Ptr::to(&mut (3 * WASM_PAGE_SIZE)),
            Ptr::to(&mut bs2.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"3 * wasm::kWasmPageSize",
            c"bs2->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            72
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * WASM_PAGE_SIZE)),
            Ptr::to(&mut bs2.byte_capacity()),
            usize,
            usize,
            c"3 * wasm::kWasmPageSize",
            c"bs2->byte_capacity()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            73
        );
    }
}

pub static BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_backing_store_test_copy_wasm_memory_test_test_info() {
    *BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyWasmMemory".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    61,
                ))
                .0,
            ),
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(),
                61,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(),
                61,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBackingStoreTestCopyWasmMemoryTest>(
                    TestFactoryImpl::<BackingStoreTestCopyWasmMemoryTest>::new_backing_store_test_copy_wasm_memory_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BackingStoreTestCopyWasmMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestCopyWasmMemoryTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub delete: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub set_up: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub test_body: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub setup: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestCopyWasmMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestCopyWasmMemoryTestVtable {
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
pub struct GrowerThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub increment: u32,
    pub max: u32,
    pub backing_store: shared_ptr<BackingStore>,
}

rt::derives!(GrowerThread, base: Thread);

impl GrowerThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<GrowerThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GROWER_THREAD_VTABLE));
        self.backing_store.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        increment: u32,
        max: u32,
        mut backing_store: shared_ptr<BackingStore>,
    ) {
        let _backing_store = rt::guard(backing_store.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"GrowerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(GROWER_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().increment = increment;
        self.m().max = max;
        self.m().backing_store = shared_ptr::new_copy(backing_store);
    }

    #[inline]
    pub unsafe fn run(&self) {
        let max_length = self.max as usize * WASM_PAGE_SIZE;
        loop {
            let current_length = self.backing_store.byte_length(MEMORY_ORDER_RELAXED);
            if current_length >= max_length {
                break;
            }
            let result = self.backing_store.grow_wasm_memory_in_place(
                self.isolate,
                self.increment as usize,
                self.max as usize,
                GrowMode::GrowBy,
            );
            let new_length = self.backing_store.byte_length(MEMORY_ORDER_RELAXED);
            if result.has_value() {
                check_le!(
                    current_length / WASM_PAGE_SIZE,
                    *result.value_mut(),
                    c"current_length / wasm::kWasmPageSize <= result.value()"
                );
                check_ge!(
                    new_length,
                    current_length + self.increment as usize,
                    c"new_length >= current_length + increment_"
                );
            } else {
                check_eq!(max_length, new_length, c"max_length == new_length");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowerThreadVtable {
    pub destroy: unsafe fn(*mut GrowerThread),
    pub delete: unsafe fn(*mut GrowerThread),
    pub run: unsafe fn(*mut GrowerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut GrowerThread),
    pub dispatch: unsafe fn(*mut GrowerThread),
}

pub static GROWER_THREAD_VTABLE: rt::Const<(rt::VTable<GrowerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GrowerThreadVtable {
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
pub struct BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

rt::derives!(BackingStoreTestRacyGrowWasmMemoryInPlaceTest, base: BackingStoreTest);

impl BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    pub unsafe fn test_body(&self) {
        let num_threads: i32 = 10;
        let max_pages: i32 = 1024;
        rt::local!(threads, [Ptr<GrowerThread>; 10]);
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = shared_ptr::from_unique_ptr(Ptr::to(
                &mut rt::scoped(BackingStore::allocate_wasm_memory(
                    self.isolate(),
                    0,
                    max_pages as usize,
                    WasmMemoryFlag::WasmMemory32,
                    SharedFlag::new(true)
                ))
                .0
            ))
        );
        for i in 0..num_threads {
            let p = rt::operator_new(size_of::<GrowerThread>()).cast::<GrowerThread>();
            p.construct(self.isolate(), 1, max_pages as u32, shared_ptr::new_copy(backing_store));
            *threads.cast::<Ptr<GrowerThread>>().offset(i as isize).m() = p;
            check!((*threads.cast::<Ptr<GrowerThread>>().offset(i as isize)).start(), c"threads[i]->Start()");
        }
        for i in 0..num_threads {
            (*threads.cast::<Ptr<GrowerThread>>().offset(i as isize)).join();
        }
        expect_eq!(
            Ptr::to(&mut (1024 * WASM_PAGE_SIZE)),
            Ptr::to(&mut backing_store.byte_length(MEMORY_ORDER_RELAXED)),
            usize,
            usize,
            c"kMaxPages * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc",
            129
        );
        for i in 0..num_threads {
            let p = *threads.cast::<Ptr<GrowerThread>>().offset(i as isize);
            if !p.is_null() {
                p.delete();
            }
        }
    }
}

pub static BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_racy_grow_wasm_memory_in_place_test_test_info() {
    *BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BackingStoreTest".p(), rt::zeroed!(allocator<i8>))).0), c"RacyGrowWasmMemoryInPlace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 110)).0), get_type_id_backing_store_test(), SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 110), SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/wasm-backing-store-unittest.cc".p(), 110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBackingStoreTestRacyGrowWasmMemoryInPlaceTest>(TestFactoryImpl::<BackingStoreTestRacyGrowWasmMemoryInPlaceTest>::new_backing_store_test_racy_grow_wasm_memory_in_place_test())).0).release().cast())
    };
}

impl BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BackingStoreTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BackingStoreTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable {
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
