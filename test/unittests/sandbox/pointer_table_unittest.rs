// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/pointer-table-unittest.cc

use std::ptr;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_INDEX_SHIFT, ExternalPointerTag, LAST_EXTERNAL_TYPE_TAG,
    NULL_CPP_HEAP_POINTER_HANDLE, NULL_EXTERNAL_POINTER_HANDLE,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::memory::{
    UniquePtrPointerTableTestCppHeapPointerTableCompactionTest,
    UniquePtrPointerTableTestCppHeapPointerTableFieldInvalidationTest,
    UniquePtrPointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest,
    UniquePtrPointerTableTestCppHeapPointerTableRandomSweepsTest,
    UniquePtrPointerTableTestExternalPointerTableCompactionTest,
    UniquePtrPointerTableTestExternalPointerTableFieldInvalidationTest,
    UniquePtrPointerTableTestExternalPointerTableHandleOverwriteBailoutsTest,
    UniquePtrPointerTableTestExternalPointerTableNewSegmentIsFreelistTest,
    UniquePtrPointerTableTestExternalPointerTableRandomSweepsTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::set::SetU32Allocator;
use crate::lib::string::string;
use crate::lib::tree::__tree_node_2;
use crate::lib::vector::VectorU32UniquePtr;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_ge, check_ne, fatal, v8_fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry, CppHeapPointerTableSpace};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace,
};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_pointer_table_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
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
pub struct PointerTableTest {
    pub base: TestWithContext,
}

rt::derives!(PointerTableTest, base: TestWithContext);

impl PointerTableTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceScope<Table, T = ExternalPointerTableSpace> {
    pub table: Ptr<Table>,
    pub space: T,
}

impl SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace> {
    #[inline]
    pub unsafe fn construct(&self, table: Ptr<CppHeapPointerTable>) {
        self.m().table = table;
        self.space.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.table.tear_down_space(self.space.p().cast());
        self.space.destroy();
    }
}

impl SpaceScope<ExternalPointerTable> {
    #[inline]
    pub unsafe fn construct(&self, table: Ptr<ExternalPointerTable>) {
        self.m().table = table;
        self.space.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.table.tear_down_space(self.space.p().cast());
        self.space.destroy();
    }
}

impl<Table: Copy, T: Copy> SpaceScope<Table, T> {
    #[inline]
    pub unsafe fn get(&self) -> Ptr<T> { self.space.p() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<T> { self.space.p() }
}

impl rt::Destroy for SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace>) {
        SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::destroy(&*this)
    }
}

impl rt::Destroy for SpaceScope<ExternalPointerTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<ExternalPointerTable>) {
        <SpaceScope<ExternalPointerTable>>::destroy(&*this)
    }
}

impl PointerTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(POINTER_TABLE_TEST_VTABLE));
        V8_FLAGS.stress_compaction.set(true);
    }

    #[inline]
    pub unsafe fn allocate_entry_with_handles<Table: Copy, T: Copy>(
        &self,
        table: Ptr<Table>,
        space: Ptr<T>,
        val: usize,
        tag: u16,
        handles: Ptr<VectorU32UniquePtr>,
    ) -> Ptr<u32>
    where
        Self: AllocateEntry<Table, T>,
    {
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, handle = <Self as AllocateEntry<Table, T>>::allocate_entry(self, table, space, val, tag));
        handles.push_back(handle.p());
        handles.back_mut().get()
    }

    #[inline]
    pub unsafe fn fill_first_segment<Table: Copy, T: Copy, U: Copy>(
        &self,
        ret: Ptr<VectorU32UniquePtr>,
        table: Ptr<Table>,
        space: Ptr<T>,
        val: usize,
        tag: u16,
    ) where
        Self: AllocateEntry<Table, T>,
    {
        *ret.m() = VectorU32UniquePtr::new();
        let _handles = rt::guard(ret);
        loop {
            self.allocate_entry_with_handles(table, space, val, tag, ret);
            if space.cast::<ExternalEntityTableSpace<U, 536870912>>().freelist_length() <= 0 {
                break;
            }
        }
        check_eq_4!(
            1,
            space.cast::<ExternalEntityTableSpace<U, 536870912>>().num_segments_for_testing(),
            c"1 == space->NumSegmentsForTesting()"
        );
        core::mem::forget(_handles);
    }

    #[inline]
    pub unsafe fn allocate_entry_cpp_heap_pointer_table(
        &self,
        table: Ptr<CppHeapPointerTable>,
        space: Ptr<CppHeapPointerTableSpace>,
        val: usize,
        tag: CppHeapPointerTag,
    ) -> unique_ptr<u32, default_delete<u32>> {
        let mut handle = make_unique::<u32, unique_ptr<u32, default_delete<u32>>>(0);
        let _handle = rt::guard(handle.p());
        *handle.deref().m() = table.allocate_and_initialize_entry(space, val, tag);
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn allocate_entry_external_pointer_table(
        &self,
        table: Ptr<ExternalPointerTable>,
        space: Ptr<ExternalPointerTableSpace>,
        val: usize,
        tag: ExternalPointerTag,
    ) -> unique_ptr<u32, default_delete<u32>> {
        let mut handle = make_unique::<u32, unique_ptr<u32, default_delete<u32>>>(0);
        let _handle = rt::guard(handle.p());
        *handle.deref().m() = table.allocate_and_initialize_entry(space, val, tag);
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn mark_all_external_pointer_table(
        &self,
        table: Ptr<ExternalPointerTable>,
        space: Ptr<ExternalPointerTableSpace>,
        handles: Ptr<VectorU32UniquePtr>,
        tag_range: CppHeapPointerTagRange,
    ) {
        for handle in rt::each(handles.begin().__i, handles.end().__i) {
            table.mark(space, *(*handle).deref(), handle.get().raw() as usize, tag_range);
        }
    }

    #[inline]
    pub unsafe fn mark_all(
        &self,
        table: Ptr<CppHeapPointerTable>,
        space: Ptr<CppHeapPointerTableSpace>,
        handles: Ptr<VectorU32UniquePtr>,
    ) {
        for handle in rt::each(handles.begin().__i, handles.end().__i) {
            table.mark(space, *(*handle).deref(), handle.get().raw() as usize);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTest),
    pub delete: unsafe fn(*mut PointerTableTest),
    pub set_up: unsafe fn(*mut PointerTableTest),
    pub tear_down: unsafe fn(*mut PointerTableTest),
    pub test_body: unsafe fn(*mut PointerTableTest),
    pub setup: unsafe fn(*mut PointerTableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_VTABLE: rt::Const<(rt::VTable<PointerTableTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestVtable {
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

pub trait AllocateEntry<Table, T>: Sized {
    unsafe fn allocate_entry(
        &self,
        table: Ptr<Table>,
        space: Ptr<T>,
        val: usize,
        tag: u16,
    ) -> unique_ptr<u32, default_delete<u32>>;
}

rt::forward!(PointerTableTest as AllocateEntry<CppHeapPointerTable, CppHeapPointerTableSpace>: allocate_entry(&self, table: Ptr<CppHeapPointerTable>, space: Ptr<CppHeapPointerTableSpace>, val: usize, tag: CppHeapPointerTag) -> unique_ptr<u32, default_delete<u32>> = Self::allocate_entry_cpp_heap_pointer_table);
rt::forward!(PointerTableTest as AllocateEntry<ExternalPointerTable, ExternalPointerTableSpace>: allocate_entry(&self, table: Ptr<ExternalPointerTable>, space: Ptr<ExternalPointerTableSpace>, val: usize, tag: ExternalPointerTag) -> unique_ptr<u32, default_delete<u32>> = Self::allocate_entry_external_pointer_table);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAddress {
    pub value: i32,
}

impl DummyAddress {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }

    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_usize(&self) -> usize { self.value.p().raw() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableCompactionTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestExternalPointerTableCompactionTest, base: PointerTableTest);

impl PointerTableTestExternalPointerTableCompactionTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).external_pointer_table();
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(self.allocate_entry_external_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<ExternalPointerTable, ExternalPointerTableSpace, ExternalPointerTableEntry>(table, space.get(), val1.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        // Allocate one more entry, which must end up on a new segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc = self.allocate_entry_external_pointer_table(table, space.get(), val2.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc.deref(),
            target_loc.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 1, c"space->freelist_length() >= 1u");
        // Now perform compaction. Start compaction and mark all live entries.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc.deref(),
            target_loc.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        check_ne!(original_handle, *target_loc.deref(), c"original_handle != *target_loc");
        let _cmp = cmp_eq_impl_usize(
            val2.p(),
            table.get(*target_loc.deref(), CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG)),
        );
        rt::check!(_cmp, v8_fatal, c"val2 == table.Get(*target_loc, kLastExternalTypeTag)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalPointerTableCompaction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 116), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestExternalPointerTableCompactionTest>(TestFactoryImpl::<PointerTableTestExternalPointerTableCompactionTest>::new_pointer_table_test_external_pointer_table_compaction_test())).0).release().cast())
    };
}

impl PointerTableTestExternalPointerTableCompactionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_COMPACTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableCompactionTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest),
    pub delete: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest),
    pub set_up: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest),
    pub tear_down: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest),
    pub test_body: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest),
    pub setup: unsafe fn(*mut PointerTableTestExternalPointerTableCompactionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestExternalPointerTableCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestExternalPointerTableCompactionTestVtable {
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
pub struct PointerTableTestCppHeapPointerTableCompactionTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestCppHeapPointerTableCompactionTest, base: PointerTableTest);

impl PointerTableTestCppHeapPointerTableCompactionTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).cpp_heap_pointer_table();
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(self.allocate_entry_cpp_heap_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(table, space.get(), val1.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        // Allocate one more entry, which must end up on a new segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc = self.allocate_entry_cpp_heap_pointer_table(table, space.get(), val2.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc.deref(), target_loc.get().raw() as usize);
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 1, c"space->freelist_length() >= 1u");
        // Now perform compaction. Start compaction and mark all live entries.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc.deref(), target_loc.get().raw() as usize);
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        check_ne!(original_handle, *target_loc.deref(), c"original_handle != *target_loc");
        let _cmp = cmp_eq_impl_usize(
            val2.p(),
            table.get(
                *target_loc.deref(),
                CppHeapPointerTagRange::new(cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"val2 == table.Get(*target_loc, CppHeapPointerTag::kFirstObjectWrappableTag)");
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_compaction_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapPointerTableCompaction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 161), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestCppHeapPointerTableCompactionTest>(TestFactoryImpl::<PointerTableTestCppHeapPointerTableCompactionTest>::new_pointer_table_test_cpp_heap_pointer_table_compaction_test())).0).release().cast())
    };
}

impl PointerTableTestCppHeapPointerTableCompactionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableCompactionTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest),
    pub delete: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest),
    pub set_up: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest),
    pub tear_down: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest),
    pub test_body: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest),
    pub setup: unsafe fn(*mut PointerTableTestCppHeapPointerTableCompactionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestCppHeapPointerTableCompactionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestCppHeapPointerTableCompactionTestVtable {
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
pub struct PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestCppHeapPointerTableFieldInvalidationTest, base: PointerTableTest);

impl PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).cpp_heap_pointer_table();
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(self.allocate_entry_cpp_heap_pointer_table(
            table,
            space.get(),
            val.to_usize(),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(table, space.get(), val.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        // Allocate entry on second segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc = self.allocate_entry_cpp_heap_pointer_table(table, space.get(), val.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.deref();
        // Free slot 0 on first segment by marking the other handles.
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc.deref(), target_loc.get().raw() as usize);
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 1, c"space->freelist_length() >= 1u");
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc.deref(), target_loc.get().raw() as usize);
        // Invalidate the field pointing to target_loc before sweeping.
        space.arrow().notify_cpp_heap_pointer_field_invalidated(target_loc.get().raw() as usize);
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        check_eq!(handle_before_sweep, *target_loc.deref(), c"handle_before_sweep == *target_loc");
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_field_invalidation_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapPointerTableFieldInvalidation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 207)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 207), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 207), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestCppHeapPointerTableFieldInvalidationTest>(TestFactoryImpl::<PointerTableTestCppHeapPointerTableFieldInvalidationTest>::new_pointer_table_test_cpp_heap_pointer_table_field_invalidation_test())).0).release().cast())
    };
}

impl PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableFieldInvalidationTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest),
    pub delete: unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest),
    pub set_up: unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest),
    pub tear_down: unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest),
    pub test_body: unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest),
    pub setup:
        unsafe fn(*mut PointerTableTestCppHeapPointerTableFieldInvalidationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestCppHeapPointerTableFieldInvalidationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestCppHeapPointerTableFieldInvalidationTestVtable {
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
pub struct PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest, base: PointerTableTest);

impl PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).cpp_heap_pointer_table();
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 = rt::scoped(self.allocate_entry_cpp_heap_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        ));
        let _dead_handle2 = rt::scoped(self.allocate_entry_cpp_heap_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(table, space.get(), val1.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        // Allocate two entries on second segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc_null = self.allocate_entry_cpp_heap_pointer_table(table, space.get(), val2.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc_valid = self.allocate_entry_cpp_heap_pointer_table(table, space.get(), val2.to_usize(), cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc_null.deref(), target_loc_null.get().raw() as usize);
        table.mark(space.get(), *target_loc_valid.deref(), target_loc_valid.get().raw() as usize);
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 2, c"space->freelist_length() >= 2u");
        // Start compaction and mark all live entries, creating evacuation entries.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all(table, space.get(), handles.p());
        table.mark(space.get(), *target_loc_null.deref(), target_loc_null.get().raw() as usize);
        table.mark(space.get(), *target_loc_valid.deref(), target_loc_valid.get().raw() as usize);
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.deref().m() = NULL_CPP_HEAP_POINTER_HANDLE;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*handles.index_mut(0)).deref();
        *target_loc_valid.deref().m() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        let _cmp = NULL_CPP_HEAP_POINTER_HANDLE == *target_loc_null.deref();
        rt::check!(_cmp, v8_fatal, c"kNullCppHeapPointerHandle == *target_loc_null");
        check_eq!(pre_frontier_handle, *target_loc_valid.deref(), c"pre_frontier_handle == *target_loc_valid");
        let _cmp = cmp_eq_impl_usize(
            val1.p(),
            table.get(
                *target_loc_valid.deref(),
                CppHeapPointerTagRange::new(cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"val1 == table.Get(*target_loc_valid, CppHeapPointerTag::kFirstObjectWrappableTag)"
        );
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_handle_overwrite_bailouts_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapPointerTableHandleOverwriteBailouts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 257)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 257), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 257), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest>(TestFactoryImpl::<PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest>::new_pointer_table_test_cpp_heap_pointer_table_handle_overwrite_bailouts_test())).0).release().cast())
    };
}

impl PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest),
    pub delete: unsafe fn(*mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest),
    pub set_up: unsafe fn(*mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest),
    pub tear_down: unsafe fn(*mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest),
    pub test_body: unsafe fn(*mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest),
    pub setup: unsafe fn(
        *mut PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTestVtable {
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
pub struct PointerTableTestExternalPointerTableFieldInvalidationTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestExternalPointerTableFieldInvalidationTest, base: PointerTableTest);

impl PointerTableTestExternalPointerTableFieldInvalidationTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).external_pointer_table();
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(self.allocate_entry_external_pointer_table(
            table,
            space.get(),
            val.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<ExternalPointerTable, ExternalPointerTableSpace, ExternalPointerTableEntry>(table, space.get(), val.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        // Allocate entry on second segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc = self.allocate_entry_external_pointer_table(table, space.get(), val.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.deref();
        // Free slot 0 on first segment by marking the other handles.
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc.deref(),
            target_loc.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 1, c"space->freelist_length() >= 1u");
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc.deref(),
            target_loc.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Invalidate the field pointing to target_loc before sweeping.
        space.arrow().notify_external_pointer_field_invalidated(
            target_loc.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        check_eq!(handle_before_sweep, *target_loc.deref(), c"handle_before_sweep == *target_loc");
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_field_invalidation_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalPointerTableFieldInvalidation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 319), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestExternalPointerTableFieldInvalidationTest>(TestFactoryImpl::<PointerTableTestExternalPointerTableFieldInvalidationTest>::new_pointer_table_test_external_pointer_table_field_invalidation_test())).0).release().cast())
    };
}

impl PointerTableTestExternalPointerTableFieldInvalidationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableFieldInvalidationTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest),
    pub delete: unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest),
    pub set_up: unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest),
    pub tear_down: unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest),
    pub test_body: unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest),
    pub setup:
        unsafe fn(*mut PointerTableTestExternalPointerTableFieldInvalidationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestExternalPointerTableFieldInvalidationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestExternalPointerTableFieldInvalidationTestVtable {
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
pub struct PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest, base: PointerTableTest);

impl PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).external_pointer_table();
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 = rt::scoped(self.allocate_entry_external_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
        ));
        let _dead_handle2 = rt::scoped(self.allocate_entry_external_pointer_table(
            table,
            space.get(),
            val1.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
        ));
        rt::object!(VectorU32UniquePtr, mut handles = self.fill_first_segment::<ExternalPointerTable, ExternalPointerTableSpace, ExternalPointerTableEntry>(table, space.get(), val1.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        // Allocate two entries on second segment.
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc_null = self.allocate_entry_external_pointer_table(table, space.get(), val2.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        rt::scoped!(unique_ptr<u32, default_delete<u32>>, target_loc_valid = self.allocate_entry_external_pointer_table(table, space.get(), val2.to_usize(), LAST_EXTERNAL_TYPE_TAG));
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc_null.deref(),
            target_loc_null.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc_valid.deref(),
            target_loc_valid.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_ge!(space.arrow().freelist_length(), 2, c"space->freelist_length() >= 2u");
        // Start compaction and mark all live entries, creating evacuation entries.
        space.arrow().start_compacting_if_needed::<{ ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE }, { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        check!(space.arrow().is_compacting(), c"space->IsCompacting()");
        self.mark_all_external_pointer_table(
            table,
            space.get(),
            handles.p(),
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc_null.deref(),
            target_loc_null.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        table.mark(
            space.get(),
            *target_loc_valid.deref(),
            target_loc_valid.get().raw() as usize,
            CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.deref().m() = NULL_EXTERNAL_POINTER_HANDLE;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*handles.index_mut(0)).deref();
        *target_loc_valid.deref().m() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters());
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        let _cmp = NULL_EXTERNAL_POINTER_HANDLE == *target_loc_null.deref();
        rt::check!(_cmp, v8_fatal, c"kNullExternalPointerHandle == *target_loc_null");
        check_eq!(pre_frontier_handle, *target_loc_valid.deref(), c"pre_frontier_handle == *target_loc_valid");
        let _cmp = cmp_eq_impl_usize(
            val1.p(),
            table.get(*target_loc_valid.deref(), CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG)),
        );
        rt::check!(_cmp, v8_fatal, c"val1 == table.Get(*target_loc_valid, kLastExternalTypeTag)");
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_handle_overwrite_bailouts_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalPointerTableHandleOverwriteBailouts".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 369)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 369), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 369), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestExternalPointerTableHandleOverwriteBailoutsTest>(TestFactoryImpl::<PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest>::new_pointer_table_test_external_pointer_table_handle_overwrite_bailouts_test())).0).release().cast())
    };
}

impl PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableHandleOverwriteBailoutsTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest),
    pub delete: unsafe fn(*mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest),
    pub set_up: unsafe fn(*mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest),
    pub tear_down: unsafe fn(*mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest),
    pub test_body: unsafe fn(*mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest),
    pub setup: unsafe fn(
        *mut PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestExternalPointerTableHandleOverwriteBailoutsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestExternalPointerTableHandleOverwriteBailoutsTestVtable {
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

/// A new segment isn't written to: its entries, all zero, are a freelist from
/// the first to the last.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableNewSegmentIsFreelistTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestExternalPointerTableNewSegmentIsFreelistTest, base: PointerTableTest);

impl PointerTableTestExternalPointerTableNewSegmentIsFreelistTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).external_pointer_table();
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val = DummyAddress::new();
        rt::scoped!(VectorU32UniquePtr, handles = VectorU32UniquePtr::new());
        self.allocate_entry_with_handles::<ExternalPointerTable, ExternalPointerTableSpace>(
            table,
            space.get(),
            val.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
            handles.p(),
        );
        let entries_per_segment = space.arrow().freelist_length().wrapping_add(1);
        let distance = (1i32 << EXTERNAL_POINTER_INDEX_SHIFT) as u32;
        for i in 1..entries_per_segment {
            check_eq!(
                entries_per_segment.wrapping_sub(i),
                space.arrow().freelist_length(),
                c"entries_per_segment - i == space->freelist_length()"
            );
            self.allocate_entry_with_handles::<ExternalPointerTable, ExternalPointerTableSpace>(
                table,
                space.get(),
                val.to_usize(),
                LAST_EXTERNAL_TYPE_TAG,
                handles.p(),
            );
            check_eq!(
                (*(*handles.index_mut((i - 1) as usize)).deref()).wrapping_add(distance),
                *(*handles.index_mut(i as usize)).deref(),
                c"*handles[i - 1] + distance == *handles[i]"
            );
        }
        check_eq_4!(0, space.arrow().freelist_length(), c"0 == space->freelist_length()");
        check_eq_4!(1, space.arrow().num_segments_for_testing(), c"1 == space->NumSegmentsForTesting()");
        // The next one is in a segment of its own.
        self.allocate_entry_with_handles::<ExternalPointerTable, ExternalPointerTableSpace>(
            table,
            space.get(),
            val.to_usize(),
            LAST_EXTERNAL_TYPE_TAG,
            handles.p(),
        );
        check_eq_4!(2, space.arrow().num_segments_for_testing(), c"2 == space->NumSegmentsForTesting()");
        check_eq!(
            entries_per_segment.wrapping_sub(1),
            space.arrow().freelist_length(),
            c"entries_per_segment - 1 == space->freelist_length()"
        );
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_NEW_SEGMENT_IS_FREELIST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_new_segment_is_freelist_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_NEW_SEGMENT_IS_FREELIST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalPointerTableNewSegmentIsFreelist".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 436)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 436), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 436), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestExternalPointerTableNewSegmentIsFreelistTest>(TestFactoryImpl::<PointerTableTestExternalPointerTableNewSegmentIsFreelistTest>::new_pointer_table_test_external_pointer_table_new_segment_is_freelist_test())).0).release().cast())
    };
}

impl PointerTableTestExternalPointerTableNewSegmentIsFreelistTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_NEW_SEGMENT_IS_FREELIST_TEST_VTABLE));
        // A new segment isn't written to: its entries, all zero, are a freelist from
        // the first to the last.
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableNewSegmentIsFreelistTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest),
    pub delete: unsafe fn(*mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest),
    pub set_up: unsafe fn(*mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest),
    pub tear_down: unsafe fn(*mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest),
    pub test_body: unsafe fn(*mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest),
    pub setup: unsafe fn(
        *mut PointerTableTestExternalPointerTableNewSegmentIsFreelistTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_NEW_SEGMENT_IS_FREELIST_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestExternalPointerTableNewSegmentIsFreelistTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestExternalPointerTableNewSegmentIsFreelistTestVtable {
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

/// Allocates and sweeps many times, so that freelists consist of entries that
/// were freed, entries that were never used, and both.
pub unsafe fn check_random_sweeps<T: Copy, U: Copy>(
    space: Ptr<T>,
    allocate: impl Fn() -> unique_ptr<u32, default_delete<u32>> + Copy,
    mark: impl Fn(Ptr<u32>) + Copy,
    sweep: impl Fn() -> u32 + Copy,
) {
    rt::local!(rng = RandomNumberGenerator::construct_with_seed(V8_FLAGS.random_seed.to_value() as isize));
    rt::scoped!(VectorU32UniquePtr, live = VectorU32UniquePtr::new());
    rt::object!(known = SetU32Allocator::construct());
    let mut entries_per_segment: u32 = 0;
    for _ in 0..100i32 {
        // Sometimes a few entries, sometimes more than one segment has.
        let count = rng.next_int_with_max(1i32.wrapping_shl(rng.next_int_with_max(16) as u32));
        for _ in 0..count {
            live.push_back(Ptr::to(&mut rt::scoped(allocate()).0));
            // No entry is given out twice.
            check!(known.insert_copy((*live.back_mut()).deref()).second, c"known.insert(*live.back()).second");
            if entries_per_segment == 0 {
                entries_per_segment =
                    space.cast::<ExternalEntityTableSpace<U, 536870912>>().freelist_length().wrapping_add(1);
            }
            let _cmp = entries_per_segment
                .wrapping_mul(space.cast::<ExternalEntityTableSpace<U, 536870912>>().num_segments_for_testing())
                as usize
                == live
                    .size()
                    .wrapping_add(space.cast::<ExternalEntityTableSpace<U, 536870912>>().freelist_length() as usize);
            rt::check!(
                _cmp,
                v8_fatal,
                c"entries_per_segment * space->NumSegmentsForTesting() == live.size() + space->freelist_length()"
            );
        }
        // From all to nothing survives, single entries or large pieces.
        let percent = rng.next_int_with_max(5).wrapping_mul(25);
        let piece: usize = 1usize.wrapping_shl(rng.next_int_with_max(12) as u32);
        rt::scoped!(VectorU32UniquePtr, survivors = VectorU32UniquePtr::new());
        let mut i: usize = 0;
        while i < live.size() {
            'next: {
                if rng.next_int_with_max(100) >= percent {
                    break 'next;
                }
                let mut k = i;
                while k < i.wrapping_add(piece).min(live.size()) {
                    mark(live.index_mut(k).get());
                    survivors.push_back(live.index_mut(k));
                    k += 1;
                }
            }
            i = i.wrapping_add(piece);
        }
        live.assign_move_u32(survivors.p());
        if sweep() as usize != live.size() {
            fatal!(c"wrong number of live entries");
        }
        known.clear::<__tree_node_2<u32>>();
        for handle in rt::each(live.begin_mut().__i, live.end_mut().__i) {
            check!(known.insert_copy((*handle).deref()).second, c"known.insert(*handle).second");
        }
        if entries_per_segment != 0 {
            let _cmp = entries_per_segment
                .wrapping_mul(space.cast::<ExternalEntityTableSpace<U, 536870912>>().num_segments_for_testing())
                as usize
                == live
                    .size()
                    .wrapping_add(space.cast::<ExternalEntityTableSpace<U, 536870912>>().freelist_length() as usize);
            rt::check!(
                _cmp,
                v8_fatal,
                c"entries_per_segment * space->NumSegmentsForTesting() == live.size() + space->freelist_length()"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableRandomSweepsTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestExternalPointerTableRandomSweepsTest, base: PointerTableTest);

impl PointerTableTestExternalPointerTableRandomSweepsTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).external_pointer_table();
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let mut val = DummyAddress::new();
        check_random_sweeps::<_, ExternalPointerTableEntry>(
            space.get(),
            {
                let val = val.p();
                move || {
                    self.allocate_entry_external_pointer_table(
                        table,
                        space.get(),
                        val.to_usize(),
                        LAST_EXTERNAL_TYPE_TAG,
                    )
                }
            },
            {
                let val = val.p();
                move |handle: Ptr<u32>| {
                    let _cmp =
                        cmp_eq_impl_usize(val, table.get(*handle, CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG)));
                    rt::check!(_cmp, v8_fatal, c"val == table.Get(*handle, kLastExternalTypeTag)");
                    table.mark(
                        space.get(),
                        *handle,
                        handle.raw() as usize,
                        CppHeapPointerTagRange::new(LAST_EXTERNAL_TYPE_TAG),
                    );
                }
            },
            move || table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters()),
        );
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_RANDOM_SWEEPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_random_sweeps_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_RANDOM_SWEEPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalPointerTableRandomSweeps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 509)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 509), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 509), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestExternalPointerTableRandomSweepsTest>(TestFactoryImpl::<PointerTableTestExternalPointerTableRandomSweepsTest>::new_pointer_table_test_external_pointer_table_random_sweeps_test())).0).release().cast())
    };
}

impl PointerTableTestExternalPointerTableRandomSweepsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_RANDOM_SWEEPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableRandomSweepsTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest),
    pub delete: unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest),
    pub set_up: unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest),
    pub tear_down: unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest),
    pub test_body: unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest),
    pub setup:
        unsafe fn(*mut PointerTableTestExternalPointerTableRandomSweepsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_RANDOM_SWEEPS_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestExternalPointerTableRandomSweepsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestExternalPointerTableRandomSweepsTestVtable {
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
pub struct PointerTableTestCppHeapPointerTableRandomSweepsTest {
    pub base: PointerTableTest,
}

rt::derives!(PointerTableTestCppHeapPointerTableRandomSweepsTest, base: PointerTableTest);

impl PointerTableTestCppHeapPointerTableRandomSweepsTest {
    pub unsafe fn test_body(&self) {
        let table = TestWithIsolate::i_isolate(self).cpp_heap_pointer_table();
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let mut val = DummyAddress::new();
        let tag = cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG;
        check_random_sweeps::<_, CppHeapPointerTableEntry>(
            space.get(),
            {
                let val = val.p();
                move || self.allocate_entry_cpp_heap_pointer_table(table, space.get(), val.to_usize(), tag)
            },
            {
                let val = val.p();
                move |handle: Ptr<u32>| {
                    let _cmp = cmp_eq_impl_usize(val, table.get(*handle, CppHeapPointerTagRange::new(tag)));
                    rt::check!(_cmp, v8_fatal, c"val == table.Get(*handle, tag)");
                    table.mark(space.get(), *handle, handle.raw() as usize);
                }
            },
            move || table.sweep_and_compact(space.get(), TestWithIsolate::i_isolate(self).counters()),
        );
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_RANDOM_SWEEPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_random_sweeps_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_RANDOM_SWEEPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PointerTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"CppHeapPointerTableRandomSweeps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_pointer_table_test(), SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 528), SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/pointer-table-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPointerTableTestCppHeapPointerTableRandomSweepsTest>(TestFactoryImpl::<PointerTableTestCppHeapPointerTableRandomSweepsTest>::new_pointer_table_test_cpp_heap_pointer_table_random_sweeps_test())).0).release().cast())
    };
}

impl PointerTableTestCppHeapPointerTableRandomSweepsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PointerTableTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_RANDOM_SWEEPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PointerTableTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableRandomSweepsTestVtable {
    pub destroy: unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest),
    pub delete: unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest),
    pub set_up: unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest),
    pub tear_down: unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest),
    pub test_body: unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest),
    pub setup:
        unsafe fn(*mut PointerTableTestCppHeapPointerTableRandomSweepsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_RANDOM_SWEEPS_TEST_VTABLE: rt::Const<(
    rt::VTable<PointerTableTestCppHeapPointerTableRandomSweepsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PointerTableTestCppHeapPointerTableRandomSweepsTestVtable {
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
