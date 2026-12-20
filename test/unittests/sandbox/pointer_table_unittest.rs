// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/pointer-table-unittest.cc

use crate::include::v8_internal::{
    LAST_EXTERNAL_TYPE_TAG, NULL_CPP_HEAP_POINTER_HANDLE, NULL_EXTERNAL_POINTER_HANDLE, TagRange,
};
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::lib::memory::{
    UniquePtrPointerTableTestCppHeapPointerTableCompactionTest,
    UniquePtrPointerTableTestCppHeapPointerTableFieldInvalidationTest,
    UniquePtrPointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest,
    UniquePtrPointerTableTestExternalPointerTableCompactionTest,
    UniquePtrPointerTableTestExternalPointerTableFieldInvalidationTest,
    UniquePtrPointerTableTestExternalPointerTableHandleOverwriteBailoutsTest, UniquePtrU32U32DefaultDelete, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorU32UniquePtrAllocator;
use crate::src::base::logging::{check, check_eq_2, check_ge_3, check_ne_4, cmp_eq_impl_3, cmp_eq_impl_i32_2, v8_fatal};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTableSpace;
use crate::src::sandbox::cppheap_pointer_table::{
    AllocateAndInitializeEntry, Construct, CppHeapPointerTable, CppHeapPointerTableEntry, CppHeapPointerTableSpace,
    Destroy,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTableSpace,
};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_usize_dummy_address;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_pointer_table_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl PointerTableTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceScope<Table, T = ExternalPointerTableSpace> {
    pub table: *mut Table,
    pub space: T,
}

impl<Table: Copy, T: Copy> SpaceScope<Table, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, table: *mut Table)
    where
        T: Construct,
    {
        (*this).table = table;
        <T as Construct>::construct(&raw mut (*this).space);
    }

    #[inline]
    pub unsafe fn destroy<U: Copy>(this: *mut Self)
    where
        T: Destroy,
    {
        ExternalEntityTable::<U, 536870912>::tear_down_space(
            (*this).table as *mut ExternalEntityTable<U, 536870912>,
            &raw mut (*this).space as *mut ExternalEntityTableSpace<U, 536870912>,
        );
        <T as Destroy>::destroy(&raw mut (*this).space);
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut T { &raw mut (*this).space }

    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut T { &raw mut (*this).space }
}

impl rt::Destroy for SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<CppHeapPointerTable, CppHeapPointerTableSpace>) {
        SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::destroy::<CppHeapPointerTableEntry>(this)
    }
}

impl rt::Destroy for SpaceScope<ExternalPointerTable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpaceScope<ExternalPointerTable>) {
        <SpaceScope<ExternalPointerTable>>::destroy::<ExternalPointerTableEntry>(this)
    }
}

impl PointerTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const POINTER_TABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_compaction, true);
    }

    #[inline]
    pub unsafe fn allocate_entry_with_handles<Table: Copy, T: Copy>(
        this: *mut Self,
        table: *mut Table,
        space: *mut T,
        val: usize,
        tag: u16,
        handles: *mut VectorU32UniquePtrAllocator,
    ) -> *mut u32
    where
        Table: AllocateAndInitializeEntry<T>,
    {
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            handle = Self::allocate_entry::<Table, T>(this, table, space, val, tag)
        );
        VectorU32UniquePtrAllocator::push_back_move(handles, &raw mut handle);
        (*VectorU32UniquePtrAllocator::back(handles)).get()
    }

    #[inline]
    pub unsafe fn allocate_entry<Table: Copy, T: Copy>(
        this: *mut Self,
        table: *mut Table,
        space: *mut T,
        val: usize,
        tag: u16,
    ) -> UniquePtrU32U32DefaultDelete
    where
        Table: AllocateAndInitializeEntry<T>,
    {
        let mut handle = make_unique::<u32>(0);
        let _handle = rt::guard(&raw mut handle);
        *handle.deref() =
            <Table as AllocateAndInitializeEntry<T>>::allocate_and_initialize_entry(table, space, val, tag);
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn fill_first_segment<Table: Copy, T: Copy, U: Copy>(
        ret: *mut VectorU32UniquePtrAllocator,
        this: *mut Self,
        table: *mut Table,
        space: *mut T,
        val: usize,
        tag: u16,
    ) where
        Table: AllocateAndInitializeEntry<T>,
    {
        *ret = VectorU32UniquePtrAllocator::new();
        let _handles = rt::guard(ret);
        loop {
            Self::allocate_entry_with_handles::<Table, T>(this, table, space, val, tag, ret);
            if ExternalEntityTableSpace::<U, 536870912>::freelist_length(
                space as *const ExternalEntityTableSpace<U, 536870912>,
            ) <= 0
            {
                break;
            }
        }
        let _cmp = cmp_eq_impl_i32_2(
            1,
            ExternalEntityTableSpace::<U, 536870912>::num_segments_for_testing(
                space as *mut ExternalEntityTableSpace<U, 536870912>,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        core::mem::forget(_handles);
    }

    #[inline]
    pub unsafe fn mark_all_external_pointer_table(
        this: *mut Self,
        table: *mut ExternalPointerTable,
        space: *mut ExternalPointerTableSpace,
        handles: *const VectorU32UniquePtrAllocator,
        tag_range: TagRange,
    ) {
        for handle in rt::each(
            VectorU32UniquePtrAllocator::begin_const(handles).__i,
            VectorU32UniquePtrAllocator::end_const(handles).__i,
        ) {
            ExternalPointerTable::mark(table, space, *(*handle).deref(), (*handle).get() as usize, tag_range);
        }
    }

    #[inline]
    pub unsafe fn mark_all(
        this: *mut Self,
        table: *mut CppHeapPointerTable,
        space: *mut CppHeapPointerTableSpace,
        handles: *const VectorU32UniquePtrAllocator,
    ) {
        for handle in rt::each(
            VectorU32UniquePtrAllocator::begin_const(handles).__i,
            VectorU32UniquePtrAllocator::end_const(handles).__i,
        ) {
            CppHeapPointerTable::mark(table, space, *(*handle).deref(), (*handle).get() as usize);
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
    type_info: std::ptr::null(),
    slots: PointerTableTestVtable {
        destroy: PointerTableTest::destroy,
        delete: |p0| unsafe {
            PointerTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    pub unsafe fn to_usize(this: *const Self) -> usize { &raw const (*this).value as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableCompactionTest {
    pub base: PointerTableTest,
}

impl PointerTableTestExternalPointerTableCompactionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::external_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle =
            rt::scoped(PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val1),
                LAST_EXTERNAL_TYPE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<
            ExternalPointerTable,
            ExternalPointerTableSpace,
            ExternalPointerTableEntry,
        >(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            DummyAddress::to_usize(&raw const val1),
            LAST_EXTERNAL_TYPE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate one more entry, which must end up on a new segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc = PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val2),
                LAST_EXTERNAL_TYPE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::freelist_length(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(
                space
            )
                as *const ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>),
            1,
            c"space->freelist_length() >= 1u"
        );
        // Now perform compaction. Start compaction and mark all live entries.
        CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(<SpaceScope<ExternalPointerTable>>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::is_compacting(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(space)
                as *const CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        check_ne_4!(original_handle, *target_loc.deref(), c"original_handle != *target_loc");
        let _cmp = cmp_eq_impl_usize_dummy_address(
            &raw const val2,
            ExternalPointerTable::get(table, *target_loc.deref(), TagRange::new(LAST_EXTERNAL_TYPE_TAG)),
        );
        rt::check!(_cmp, v8_fatal, c"val2 == table.Get(*target_loc, kLastExternalTypeTag)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestExternalPointerTableCompactionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalPointerTableCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrPointerTableTestExternalPointerTableCompactionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PointerTableTestExternalPointerTableCompactionTest>>(TestFactoryImplVtable::<PointerTableTestExternalPointerTableCompactionTest>::new_pointer_table_test_external_pointer_table_compaction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestExternalPointerTableCompactionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_COMPACTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestExternalPointerTableCompactionTestVtable {
        destroy: PointerTableTestExternalPointerTableCompactionTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestExternalPointerTableCompactionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestExternalPointerTableCompactionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableCompactionTest {
    pub base: PointerTableTest,
}

impl PointerTableTestCppHeapPointerTableCompactionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::cpp_heap_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle =
            rt::scoped(PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val1),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate one more entry, which must end up on a new segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc = PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val2),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
        );
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::freelist_length(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>),
            1,
            c"space->freelist_length() >= 1u"
        );
        // Now perform compaction. Start compaction and mark all live entries.
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::is_compacting(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
        );
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        check_ne_4!(original_handle, *target_loc.deref(), c"original_handle != *target_loc");
        let _cmp = cmp_eq_impl_usize_dummy_address(
            &raw const val2,
            CppHeapPointerTable::get(
                table,
                *target_loc.deref(),
                TagRange::new(cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"val2 == table.Get(*target_loc, CppHeapPointerTag::kFirstObjectWrappableTag)");
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_compaction_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestCppHeapPointerTableCompactionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppHeapPointerTableCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrPointerTableTestCppHeapPointerTableCompactionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PointerTableTestCppHeapPointerTableCompactionTest>>(TestFactoryImplVtable::<PointerTableTestCppHeapPointerTableCompactionTest>::new_pointer_table_test_cpp_heap_pointer_table_compaction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestCppHeapPointerTableCompactionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_COMPACTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestCppHeapPointerTableCompactionTestVtable {
        destroy: PointerTableTestCppHeapPointerTableCompactionTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestCppHeapPointerTableCompactionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestCppHeapPointerTableCompactionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    pub base: PointerTableTest,
}

impl PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::cpp_heap_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle =
            rt::scoped(PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            DummyAddress::to_usize(&raw const val),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate entry on second segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc = PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.deref();
        // Free slot 0 on first segment by marking the other handles.
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
        );
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::freelist_length(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>),
            1,
            c"space->freelist_length() >= 1u"
        );
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::is_compacting(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
        );
        // Invalidate the field pointing to target_loc before sweeping.
        CppHeapPointerTableSpace::notify_cpp_heap_pointer_field_invalidated(
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space),
            target_loc.get() as usize,
        );
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        check_eq_2!(handle_before_sweep, *target_loc.deref(), c"handle_before_sweep == *target_loc");
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_field_invalidation_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestCppHeapPointerTableFieldInvalidationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppHeapPointerTableFieldInvalidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    204,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                204,
            ),
            UniquePtrPointerTableTestCppHeapPointerTableFieldInvalidationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PointerTableTestCppHeapPointerTableFieldInvalidationTest>>(TestFactoryImplVtable::<PointerTableTestCppHeapPointerTableFieldInvalidationTest>::new_pointer_table_test_cpp_heap_pointer_table_field_invalidation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestCppHeapPointerTableFieldInvalidationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestCppHeapPointerTableFieldInvalidationTestVtable {
        destroy: PointerTableTestCppHeapPointerTableFieldInvalidationTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestCppHeapPointerTableFieldInvalidationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestCppHeapPointerTableFieldInvalidationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    pub base: PointerTableTest,
}

impl PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::cpp_heap_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(space = SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 =
            rt::scoped(PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val1),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
            ));
        let _dead_handle2 =
            rt::scoped(PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val1),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<CppHeapPointerTable, CppHeapPointerTableSpace, CppHeapPointerTableEntry>(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate two entries on second segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc_null = PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val2),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG
            )
        );
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc_valid = PointerTableTest::allocate_entry::<CppHeapPointerTable, CppHeapPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
                DummyAddress::to_usize(&raw const val2),
                cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc_null.deref(),
            target_loc_null.get() as usize,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc_valid.deref(),
            target_loc_valid.get() as usize,
        );
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::freelist_length(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>),
            2,
            c"space->freelist_length() >= 2u"
        );
        // Start compaction and mark all live entries, creating evacuation entries.
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::is_compacting(SpaceScope::<
                CppHeapPointerTable,
                CppHeapPointerTableSpace,
            >::arrow(space)
                as *const CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all(
            this as *mut PointerTableTest,
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc_null.deref(),
            target_loc_null.get() as usize,
        );
        CppHeapPointerTable::mark(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            *target_loc_valid.deref(),
            target_loc_valid.get() as usize,
        );
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.deref() = NULL_CPP_HEAP_POINTER_HANDLE;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*VectorU32UniquePtrAllocator::index(&raw mut handles, 0)).deref();
        *target_loc_valid.deref() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        CppHeapPointerTable::sweep_and_compact(
            table,
            SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::num_segments_for_testing(
                    SpaceScope::<CppHeapPointerTable, CppHeapPointerTableSpace>::arrow(space)
                        as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = cmp_eq_impl_3(NULL_CPP_HEAP_POINTER_HANDLE, *target_loc_null.deref());
        rt::check!(_cmp, v8_fatal, c"kNullCppHeapPointerHandle == *target_loc_null");
        check_eq_2!(pre_frontier_handle, *target_loc_valid.deref(), c"pre_frontier_handle == *target_loc_valid");
        let _cmp = cmp_eq_impl_usize_dummy_address(
            &raw const val1,
            CppHeapPointerTable::get(
                table,
                *target_loc_valid.deref(),
                TagRange::new(cpp_heap_pointer_tag::FIRST_OBJECT_WRAPPABLE_TAG),
            ),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"val1 == table.Get(*target_loc_valid, CppHeapPointerTag::kFirstObjectWrappableTag)"
        );
    }
}

pub static POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_cpp_heap_pointer_table_handle_overwrite_bailouts_test_test_info() {
    *POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CppHeapPointerTableHandleOverwriteBailouts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                254,
            ),
            UniquePtrPointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest>>(TestFactoryImplVtable::<PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest>::new_pointer_table_test_cpp_heap_pointer_table_handle_overwrite_bailouts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_CPP_HEAP_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTestVtable {
        destroy: PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestCppHeapPointerTableHandleOverwriteBailoutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableFieldInvalidationTest {
    pub base: PointerTableTest,
}

impl PointerTableTestExternalPointerTableFieldInvalidationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::external_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle =
            rt::scoped(PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val),
                LAST_EXTERNAL_TYPE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<
            ExternalPointerTable,
            ExternalPointerTableSpace,
            ExternalPointerTableEntry,
        >(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            DummyAddress::to_usize(&raw const val),
            LAST_EXTERNAL_TYPE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate entry on second segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc = PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val),
                LAST_EXTERNAL_TYPE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.deref();
        // Free slot 0 on first segment by marking the other handles.
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::freelist_length(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(
                space
            )
                as *const ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>),
            1,
            c"space->freelist_length() >= 1u"
        );
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(<SpaceScope<ExternalPointerTable>>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::is_compacting(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(space)
                as *const CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc.deref(),
            target_loc.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Invalidate the field pointing to target_loc before sweeping.
        ExternalPointerTableSpace::notify_external_pointer_field_invalidated(
            <SpaceScope<ExternalPointerTable>>::arrow(space),
            target_loc.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        check_eq_2!(handle_before_sweep, *target_loc.deref(), c"handle_before_sweep == *target_loc");
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_field_invalidation_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestExternalPointerTableFieldInvalidationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalPointerTableFieldInvalidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                316,
            ),
            UniquePtrPointerTableTestExternalPointerTableFieldInvalidationTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<PointerTableTestExternalPointerTableFieldInvalidationTest>,
                >(TestFactoryImplVtable::<
                    PointerTableTestExternalPointerTableFieldInvalidationTest,
                >::new_pointer_table_test_external_pointer_table_field_invalidation_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestExternalPointerTableFieldInvalidationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_FIELD_INVALIDATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestExternalPointerTableFieldInvalidationTestVtable {
        destroy: PointerTableTestExternalPointerTableFieldInvalidationTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestExternalPointerTableFieldInvalidationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestExternalPointerTableFieldInvalidationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    pub base: PointerTableTest,
}

impl PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let table = Isolate::external_pointer_table(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        rt::object!(SpaceScope<ExternalPointerTable>, space = <SpaceScope<ExternalPointerTable>>::construct(table));
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 =
            rt::scoped(PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val1),
                LAST_EXTERNAL_TYPE_TAG,
            ));
        let _dead_handle2 =
            rt::scoped(PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val1),
                LAST_EXTERNAL_TYPE_TAG,
            ));
        let mut handles = rt::room!(VectorU32UniquePtrAllocator);
        PointerTableTest::fill_first_segment::<
            ExternalPointerTable,
            ExternalPointerTableSpace,
            ExternalPointerTableEntry,
        >(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            DummyAddress::to_usize(&raw const val1),
            LAST_EXTERNAL_TYPE_TAG,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate two entries on second segment.
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc_null = PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val2),
                LAST_EXTERNAL_TYPE_TAG
            )
        );
        rt::scoped!(
            UniquePtrU32U32DefaultDelete,
            target_loc_valid = PointerTableTest::allocate_entry::<ExternalPointerTable, ExternalPointerTableSpace>(
                this as *mut PointerTableTest,
                table,
                <SpaceScope<ExternalPointerTable>>::get(space),
                DummyAddress::to_usize(&raw const val2),
                LAST_EXTERNAL_TYPE_TAG
            )
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc_null.deref(),
            target_loc_null.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc_valid.deref(),
            target_loc_valid.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                2,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"2 == space->NumSegmentsForTesting()");
        check_ge_3!(
            ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::freelist_length(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(
                space
            )
                as *const ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>),
            2,
            c"space->freelist_length() >= 2u"
        );
        // Start compaction and mark all live entries, creating evacuation entries.
        CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::start_compacting_if_needed::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(<SpaceScope<ExternalPointerTable>>::arrow(space)
            as *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);
        check!(
            CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::is_compacting(<SpaceScope<
                ExternalPointerTable,
            >>::arrow(space)
                as *const CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>),
            c"space->IsCompacting()"
        );
        PointerTableTest::mark_all_external_pointer_table(
            this as *mut PointerTableTest,
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            &raw const handles,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc_null.deref(),
            target_loc_null.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        ExternalPointerTable::mark(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            *target_loc_valid.deref(),
            target_loc_valid.get() as usize,
            TagRange::new(LAST_EXTERNAL_TYPE_TAG),
        );
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.deref() = NULL_EXTERNAL_POINTER_HANDLE;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*VectorU32UniquePtrAllocator::index(&raw mut handles, 0)).deref();
        *target_loc_valid.deref() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        ExternalPointerTable::sweep_and_compact(
            table,
            <SpaceScope<ExternalPointerTable>>::get(space),
            Isolate::counters(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        let _cmp =
            cmp_eq_impl_i32_2(
                1,
                ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::num_segments_for_testing(
                    <SpaceScope<ExternalPointerTable>>::arrow(space)
                        as *mut ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>,
                ),
            );
        rt::check!(_cmp, v8_fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = cmp_eq_impl_3(NULL_EXTERNAL_POINTER_HANDLE, *target_loc_null.deref());
        rt::check!(_cmp, v8_fatal, c"kNullExternalPointerHandle == *target_loc_null");
        check_eq_2!(pre_frontier_handle, *target_loc_valid.deref(), c"pre_frontier_handle == *target_loc_valid");
        let _cmp = cmp_eq_impl_usize_dummy_address(
            &raw const val1,
            ExternalPointerTable::get(table, *target_loc_valid.deref(), TagRange::new(LAST_EXTERNAL_TYPE_TAG)),
        );
        rt::check!(_cmp, v8_fatal, c"val1 == table.Get(*target_loc_valid, kLastExternalTypeTag)");
    }
}

pub static POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pointer_table_test_external_pointer_table_handle_overwrite_bailouts_test_test_info() {
    *POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPointerTableTestExternalPointerTableHandleOverwriteBailoutsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalPointerTableHandleOverwriteBailouts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    366,
                );
                t_2.live()
            },
            get_type_id_pointer_table_test(),
            SuiteApiResolver::<PointerTableTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<PointerTableTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                366,
            ),
            UniquePtrPointerTableTestExternalPointerTableHandleOverwriteBailoutsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest>>(TestFactoryImplVtable::<PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest>::new_pointer_table_test_external_pointer_table_handle_overwrite_bailouts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PointerTableTest::construct(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const POINTER_TABLE_TEST_EXTERNAL_POINTER_TABLE_HANDLE_OVERWRITE_BAILOUTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PointerTableTest::destroy(this as *mut PointerTableTest); }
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
    type_info: std::ptr::null(),
    slots: PointerTableTestExternalPointerTableHandleOverwriteBailoutsTestVtable {
        destroy: PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest::destroy,
        delete: |p0| unsafe {
            PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PointerTableTestExternalPointerTableHandleOverwriteBailoutsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
