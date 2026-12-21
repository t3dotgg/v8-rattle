// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-object-header-unittest.cc

use std::ptr;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_ref_base, atomic_ref};
use crate::lib::memory::{
    UniquePtrHeapObjectHeaderTestAllocatedSizeTest,
    UniquePtrHeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest,
    UniquePtrHeapObjectHeaderTestConstructorTest, UniquePtrHeapObjectHeaderTestGetGCInfoIndexTest,
    UniquePtrHeapObjectHeaderTestIsLargeObjectTest, UniquePtrHeapObjectHeaderTestMarkObjectAsFullyConstructedTest,
    UniquePtrHeapObjectHeaderTestPayloadEndTest, UniquePtrHeapObjectHeaderTestPayloadTest,
    UniquePtrHeapObjectHeaderTestTryMarkTest, UniquePtrHeapObjectHeaderTestUnmarkTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, ALLOCATION_MASK, AccessMode};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructorTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestConstructorTest, base: Test);

impl HeapObjectHeaderTestConstructorTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_eq!(
            size.p(),
            Ptr::to(&mut header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"kSize",
            c"header.AllocatedSize()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            24
        );
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            25
        );
        expect_true!(
            header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsInConstruction()",
            26
        );
        expect_false_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            27
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"Constructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 20), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestConstructorTest>(TestFactoryImpl::<HeapObjectHeaderTestConstructorTest>::new_heap_object_header_test_constructor_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructorTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestConstructorTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestConstructorTestVtable {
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
pub struct HeapObjectHeaderTestPayloadTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestPayloadTest, base: Test);

impl HeapObjectHeaderTestPayloadTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_u8(c"reinterpret_cast<ConstAddress>(&header) + sizeof(HeapObjectHeader)".p(), c"header.ObjectStart()".p(), Ptr::to(&mut header.cast::<u8>().add(size_of::<HeapObjectHeader>())), Ptr::to(&mut header.object_start())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                    35,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_payload_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Payload".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    30,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                30,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestPayloadTest>(
                    TestFactoryImpl::<HeapObjectHeaderTestPayloadTest>::new_heap_object_header_test_payload_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapObjectHeaderTestPayloadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestPayloadTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestPayloadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_TEST_VTABLE: rt::Const<
    (rt::VTable<HeapObjectHeaderTestPayloadTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestPayloadTestVtable {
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
pub struct HeapObjectHeaderTestPayloadEndTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestPayloadEndTest, base: Test);

impl HeapObjectHeaderTestPayloadEndTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_str_u8(c"reinterpret_cast<ConstAddress>(&header) + kSize".p(), c"header.ObjectEnd()".p(), Ptr::to(&mut header.cast::<u8>().add(size)), Ptr::to(&mut header.object_end())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                    43,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_payload_end_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PayloadEnd".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    38,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                38,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestPayloadEndTest>(
                    TestFactoryImpl::<HeapObjectHeaderTestPayloadEndTest>::new_heap_object_header_test_payload_end_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapObjectHeaderTestPayloadEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestPayloadEndTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestPayloadEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_PAYLOAD_END_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestPayloadEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestPayloadEndTestVtable {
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
pub struct HeapObjectHeaderTestGetGCInfoIndexTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestGetGCInfoIndexTest, base: Test);

impl HeapObjectHeaderTestGetGCInfoIndexTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            50
        );
        expect_eq_2!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::Atomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex<AccessMode::kAtomic>()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            51
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_get_gc_info_index_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetGCInfoIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 46), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestGetGCInfoIndexTest>(TestFactoryImpl::<HeapObjectHeaderTestGetGCInfoIndexTest>::new_heap_object_header_test_get_gc_info_index_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestGetGCInfoIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestGetGCInfoIndexTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestGetGCInfoIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_GET_GC_INFO_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestGetGCInfoIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestGetGCInfoIndexTestVtable {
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
pub struct HeapObjectHeaderTestAllocatedSizeTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestAllocatedSizeTest, base: Test);

impl HeapObjectHeaderTestAllocatedSizeTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 23;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_eq!(
            size.p(),
            Ptr::to(&mut header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"kSize",
            c"header.AllocatedSize()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            58
        );
        expect_eq_2!(
            size.p(),
            Ptr::to(&mut header.allocated_size::<{ AccessMode::Atomic as u8 }>()),
            usize,
            usize,
            c"kSize",
            c"header.AllocatedSize<AccessMode::kAtomic>()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            59
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_allocated_size_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocatedSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 54), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestAllocatedSizeTest>(TestFactoryImpl::<HeapObjectHeaderTestAllocatedSizeTest>::new_heap_object_header_test_allocated_size_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestAllocatedSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestAllocatedSizeTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestAllocatedSizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_ALLOCATED_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestAllocatedSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestAllocatedSizeTestVtable {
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
pub struct HeapObjectHeaderTestIsLargeObjectTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestIsLargeObjectTest, base: Test);

impl HeapObjectHeaderTestIsLargeObjectTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 23;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_eq!(
            Ptr::to(&mut false),
            Ptr::to(&mut header.is_large_object::<{ AccessMode::NonAtomic as u8 }>()),
            bool,
            bool,
            c"false",
            c"header.IsLargeObject()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            66
        );
        expect_eq!(
            Ptr::to(&mut false),
            Ptr::to(&mut header.is_large_object::<{ AccessMode::Atomic as u8 }>()),
            bool,
            bool,
            c"false",
            c"header.IsLargeObject<AccessMode::kAtomic>()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            67
        );
        rt::local!(large_header = HeapObjectHeader::construct(0, (17i32 + 1) as u16));
        expect_eq!(
            Ptr::to(&mut true),
            Ptr::to(&mut large_header.is_large_object::<{ AccessMode::NonAtomic as u8 }>()),
            bool,
            bool,
            c"true",
            c"large_header.IsLargeObject()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            69
        );
        expect_eq_2!(
            Ptr::to(&mut true),
            Ptr::to(&mut large_header.is_large_object::<{ AccessMode::Atomic as u8 }>()),
            bool,
            bool,
            c"true",
            c"large_header.IsLargeObject<AccessMode::kAtomic>()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            70
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_is_large_object_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsLargeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 62), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestIsLargeObjectTest>(TestFactoryImpl::<HeapObjectHeaderTestIsLargeObjectTest>::new_heap_object_header_test_is_large_object_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestIsLargeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestIsLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestIsLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_IS_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestIsLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestIsLargeObjectTestVtable {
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
pub struct HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestMarkObjectAsFullyConstructedTest, base: Test);

impl HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_true!(
            header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsInConstruction()",
            77
        );
        header.mark_as_fully_constructed();
        expect_false!(
            header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsInConstruction()",
            79
        );
        // Size shares the same bitfield and should be unaffected by
        // mark_object_as_fully_constructed.
        expect_eq_2!(
            size.p(),
            Ptr::to(&mut header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()),
            usize,
            usize,
            c"kSize",
            c"header.AllocatedSize()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            82
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_mark_object_as_fully_constructed_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"MarkObjectAsFullyConstructed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 73), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestMarkObjectAsFullyConstructedTest>(TestFactoryImpl::<HeapObjectHeaderTestMarkObjectAsFullyConstructedTest>::new_heap_object_header_test_mark_object_as_fully_constructed_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestMarkObjectAsFullyConstructedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest),
    pub setup:
        unsafe fn(*mut HeapObjectHeaderTestMarkObjectAsFullyConstructedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_MARK_OBJECT_AS_FULLY_CONSTRUCTED_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestMarkObjectAsFullyConstructedTestVtable {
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
pub struct HeapObjectHeaderTestTryMarkTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestTryMarkTest, base: Test);

impl HeapObjectHeaderTestTryMarkTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 7;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            89
        );
        expect_true!(
            header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.TryMarkAtomic()",
            90
        );
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // try_mark_atomic.
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            93
        );
        expect_false!(
            header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.TryMarkAtomic()",
            94
        );
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // try_mark_atomic.
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            97
        );
        expect_true_2!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            98
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_try_mark_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TryMark".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    85,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                85,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                85,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestTryMarkTest>(
                    TestFactoryImpl::<HeapObjectHeaderTestTryMarkTest>::new_heap_object_header_test_try_mark_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapObjectHeaderTestTryMarkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestTryMarkTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestTryMarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_TRY_MARK_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestTryMarkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestTryMarkTestVtable {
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
pub struct HeapObjectHeaderTestUnmarkTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestUnmarkTest, base: Test);

impl HeapObjectHeaderTestUnmarkTest {
    pub unsafe fn test_body(&self) {
        let gc_info_index: u16 = 17;
        let size = ALLOCATION_GRANULARITY * 7;
        rt::local!(header = HeapObjectHeader::construct(size, gc_info_index));
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            105
        );
        expect_true!(
            header.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.TryMarkAtomic()",
            106
        );
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            107
        );
        expect_true!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            108
        );
        header.unmark::<{ AccessMode::NonAtomic as u8 }>();
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            111
        );
        expect_false!(
            header.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header.IsMarked()",
            112
        );
        rt::local!(header2 = HeapObjectHeader::construct(size, gc_info_index));
        expect_false!(
            header2.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header2.IsMarked()",
            114
        );
        expect_true!(
            header2.try_mark_atomic(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header2.TryMarkAtomic()",
            115
        );
        expect_true!(
            header2.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header2.IsMarked()",
            116
        );
        header2.unmark::<{ AccessMode::Atomic as u8 }>();
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        expect_eq!(
            gc_info_index.p(),
            Ptr::to(&mut header2.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>()),
            u16,
            u16,
            c"kGCInfoIndex",
            c"header2.GetGCInfoIndex()",
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            119
        );
        expect_false_2!(
            header2.is_marked::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc",
            c"header2.IsMarked()",
            120
        );
    }
}

pub static HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_unmark_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unmark".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    101,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                101,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(),
                101,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestUnmarkTest>(
                    TestFactoryImpl::<HeapObjectHeaderTestUnmarkTest>::new_heap_object_header_test_unmark_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HeapObjectHeaderTestUnmarkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestUnmarkTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest),
    pub setup: unsafe fn(*mut HeapObjectHeaderTestUnmarkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_UNMARK_TEST_VTABLE: rt::Const<(rt::VTable<HeapObjectHeaderTestUnmarkTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapObjectHeaderTestUnmarkTestVtable {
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
pub struct Payload {
    pub value: usize,
}

impl Payload {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 5 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThread {
    pub base: Thread,
    pub header: Ptr<HeapObjectHeader>,
    pub payload: Ptr<Payload>,
}

rt::derives!(ConcurrentGCThread, base: Thread);

impl ConcurrentGCThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, header: Ptr<HeapObjectHeader>, payload: Ptr<Payload>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"Thread accessing object.".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_GC_THREAD_VTABLE));
        self.m().header = header;
        self.m().payload = payload;
    }

    #[inline]
    pub unsafe fn run(&self) {
        while self.header.is_in_construction::<{ AccessMode::Atomic as u8 }>() {}
        use_!(Use::new(Ptr::to(&mut __atomic_ref_base::<usize>::load(
            atomic_ref::new::<8>(self.payload.value.p()).base,
            MEMORY_ORDER_RELAXED
        ))));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentGCThread),
    pub delete: unsafe fn(*mut ConcurrentGCThread),
    pub run: unsafe fn(*mut ConcurrentGCThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentGCThread),
    pub dispatch: unsafe fn(*mut ConcurrentGCThread),
}

impl rt::Destroy for ConcurrentGCThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentGCThread) { ConcurrentGCThread::destroy(&*this) }
}

pub static CONCURRENT_GC_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentGCThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentGCThreadVtable {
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
pub struct HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    pub base: Test,
}

rt::derives!(HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest, base: Test);

impl HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    pub unsafe fn test_body(&self) {
        // Object publishing: Test checks that non-atomic stores in the payload can be
        // guarded using MarkObjectAsFullyConstructed/IsInConstruction. The test
        // relies on TSAN to find data races.
        let size: usize = (size_of::<HeapObjectHeader>() + size_of::<Payload>() + ALLOCATION_MASK) & !ALLOCATION_MASK;
        rt::local!(data, rt::Align8<[i8; 16]>);
        let header = (*data).0.p().cast::<HeapObjectHeader>();
        header.construct(size, 1);
        rt::object!(gc_thread = ConcurrentGCThread::construct(header, header.object_start().cast()));
        check!(gc_thread.start(), c"gc_thread.Start()");
        rt::new_at(header.object_start().cast::<Payload>(), Payload::new());
        header.mark_as_fully_constructed();
        gc_thread.join();
    }
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_object_header_test_construction_bit_protects_non_atomic_writes_test_test_info() {
    *HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapObjectHeaderTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructionBitProtectsNonAtomicWrites".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 150)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 150), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".p(), 150), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest>(TestFactoryImpl::<HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest>::new_heap_object_header_test_construction_bit_protects_non_atomic_writes_test())).0).release().cast())
    };
}

impl HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub delete: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub set_up: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub tear_down: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub test_body: unsafe fn(*mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest),
    pub setup: unsafe fn(
        *mut HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_OBJECT_HEADER_TEST_CONSTRUCTION_BIT_PROTECTS_NON_ATOMIC_WRITES_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapObjectHeaderTestConstructionBitProtectsNonAtomicWritesTestVtable {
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
