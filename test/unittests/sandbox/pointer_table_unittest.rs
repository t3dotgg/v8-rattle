// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/pointer-table-unittest.cc

use crate::include::v8_internal::{
    ExternalPointerTag, TagRange, kLastExternalTypeTag, kNullCppHeapPointerHandle, kNullExternalPointerHandle,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_10e3_110e3, __Cr_unique_ptr_4dc6_b4dc6, __Cr_unique_ptr_fc3c_4fc3c, make_unique_T_712,
    unique_ptr_2d48, unique_ptr_a880, unique_ptr_cf9f, unique_ptr_u32,
};
use crate::lib::__vector::vector::vector_unique_ptr_u32;
use crate::lib::string::string;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_i32_T_443_64a3b, base_CmpNEImpl_T_T_425_f95b9,
};
use crate::src::builtins::copies::src::base::logging::CmpGEImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::sandbox::compactible_external_entity_table::CompactibleExternalEntityTable_Space;
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTable, CppHeapPointerTableEntry, CppHeapPointerTable_Space};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::external_pointer_table::{
    ExternalPointerTable, ExternalPointerTableEntry, ExternalPointerTable_Space,
};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_DummyAddress_ref_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PointerTableTest;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest),
    pub delete: unsafe fn(*mut PointerTableTest),
    pub SetUp: unsafe fn(*mut PointerTableTest),
    pub TearDown: unsafe fn(*mut PointerTableTest),
    pub TestBody: unsafe fn(*mut PointerTableTest),
    pub Setup: unsafe fn(*mut PointerTableTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_VTABLE: rt::Const<(rt::VTable<PointerTableTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_vtable {
        destroy: PointerTableTest::dtor,
        delete: |p0| unsafe {
            PointerTableTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const PointerTableTest_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_compaction, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_SpaceScope<Table, T> {
    pub table_: *mut Table,
    pub space_: T,
}

impl rt::Destroy for PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space>) {
        PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::internal_dtor_cb10b(this)
    }
}

impl rt::Destroy for PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space>) {
        PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::internal_dtor_55155(this)
    }
}

impl PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, table: *mut CppHeapPointerTable) {
        (*this).table_ = table;
        CppHeapPointerTable_Space::ctor(&raw mut (*this).space_);
    }

    #[inline]
    pub unsafe fn internal_dtor_cb10b(this: *mut Self) {
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::TearDownSpace(
            (*this).table_ as *mut ExternalEntityTable<CppHeapPointerTableEntry, 536870912>,
            &raw mut (*this).space_ as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
        );
        CppHeapPointerTable_Space::dtor(&raw mut (*this).space_);
    }
}

impl PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space> {
    #[inline]
    pub unsafe fn ctor_ExternalPointerTable_ptr(this: *mut Self, table: *mut ExternalPointerTable) {
        (*this).table_ = table;
        ExternalPointerTable_Space::ctor(&raw mut (*this).space_);
    }

    #[inline]
    pub unsafe fn internal_dtor_55155(this: *mut Self) {
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::TearDownSpace(
            (*this).table_ as *mut ExternalEntityTable<ExternalPointerTableEntry, 536870912>,
            &raw mut (*this).space_ as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
        );
        ExternalPointerTable_Space::dtor(&raw mut (*this).space_);
    }
}

impl<Table: Copy, T: Copy> PointerTableTest_SpaceScope<Table, T> {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut T { &raw mut (*this).space_ }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut T { &raw mut (*this).space_ }
}

impl PointerTableTest {
    #[inline]
    pub unsafe fn AllocateEntry_d13b(
        this: *mut Self,
        table: *mut CppHeapPointerTable,
        space: *mut CppHeapPointerTable_Space,
        val: usize,
        tag: CppHeapPointerTag,
        handles: *mut vector_unique_ptr_u32,
    ) -> *mut u32 {
        let mut handle = Self::AllocateEntry_8e7e(this, table, space, val, tag);
        let _handle = rt::guard(&raw mut handle);
        vector_unique_ptr_u32::__Cr_push_back_T_73067(handles, &raw mut handle);
        (*vector_unique_ptr_u32::back(handles)).get()
    }

    #[inline]
    pub unsafe fn AllocateEntry_48ee(
        this: *mut Self,
        table: *mut ExternalPointerTable,
        space: *mut ExternalPointerTable_Space,
        val: usize,
        tag: ExternalPointerTag,
        handles: *mut vector_unique_ptr_u32,
    ) -> *mut u32 {
        let mut handle = Self::AllocateEntry_2f0d(this, table, space, val, tag);
        let _handle = rt::guard(&raw mut handle);
        vector_unique_ptr_u32::__Cr_push_back_T_73067(handles, &raw mut handle);
        (*vector_unique_ptr_u32::back(handles)).get()
    }

    #[inline]
    pub unsafe fn AllocateEntry_8e7e(
        this: *mut Self,
        table: *mut CppHeapPointerTable,
        space: *mut CppHeapPointerTable_Space,
        val: usize,
        tag: CppHeapPointerTag,
    ) -> unique_ptr_u32 {
        let mut handle = make_unique_T_712::<u32>(0);
        let _handle = rt::guard(&raw mut handle);
        *handle.op_deref() = CppHeapPointerTable::AllocateAndInitializeEntry(table, space, val, tag);
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn AllocateEntry_2f0d(
        this: *mut Self,
        table: *mut ExternalPointerTable,
        space: *mut ExternalPointerTable_Space,
        val: usize,
        tag: ExternalPointerTag,
    ) -> unique_ptr_u32 {
        let mut handle = make_unique_T_712::<u32>(0);
        let _handle = rt::guard(&raw mut handle);
        *handle.op_deref() = ExternalPointerTable::AllocateAndInitializeEntry(table, space, val, tag);
        core::mem::forget(_handle);
        handle
    }

    #[inline]
    pub unsafe fn FillFirstSegment_5dd3(
        ret: *mut vector_unique_ptr_u32,
        this: *mut Self,
        table: *mut CppHeapPointerTable,
        space: *mut CppHeapPointerTable_Space,
        val: usize,
        tag: CppHeapPointerTag,
    ) {
        *ret = vector_unique_ptr_u32::new();
        let _handles = rt::guard(ret);
        loop {
            Self::AllocateEntry_d13b(this, table, space, val, tag, ret);
            if ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::freelist_length(
                space as *const ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ) <= 0
            {
                break;
            }
        }
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        core::mem::forget(_handles);
    }

    #[inline]
    pub unsafe fn FillFirstSegment_eaa7(
        ret: *mut vector_unique_ptr_u32,
        this: *mut Self,
        table: *mut ExternalPointerTable,
        space: *mut ExternalPointerTable_Space,
        val: usize,
        tag: ExternalPointerTag,
    ) {
        *ret = vector_unique_ptr_u32::new();
        let _handles = rt::guard(ret);
        loop {
            Self::AllocateEntry_48ee(this, table, space, val, tag, ret);
            if ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::freelist_length(
                space as *const ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ) <= 0
            {
                break;
            }
        }
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        core::mem::forget(_handles);
    }

    #[inline]
    pub unsafe fn MarkAll_ExternalPointerTable_ref(
        this: *mut Self,
        table: *mut ExternalPointerTable,
        space: *mut ExternalPointerTable_Space,
        handles: *const vector_unique_ptr_u32,
        tag_range: TagRange,
    ) {
        for handle in
            rt::each(vector_unique_ptr_u32::begin_const(handles).__i_, vector_unique_ptr_u32::end_const(handles).__i_)
        {
            ExternalPointerTable::Mark(table, space, *(*handle).op_deref(), (*handle).get() as usize, tag_range);
        }
    }

    #[inline]
    pub unsafe fn MarkAll(
        this: *mut Self,
        table: *mut CppHeapPointerTable,
        space: *mut CppHeapPointerTable_Space,
        handles: *const vector_unique_ptr_u32,
    ) {
        for handle in
            rt::each(vector_unique_ptr_u32::begin_const(handles).__i_, vector_unique_ptr_u32::end_const(handles).__i_)
        {
            CppHeapPointerTable::Mark(table, space, *(*handle).op_deref(), (*handle).get() as usize);
        }
    }
}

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
pub struct PointerTableTest_ExternalPointerTableCompaction_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_ExternalPointerTableCompaction_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test),
    pub delete: unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test),
    pub Setup:
        unsafe fn(*mut PointerTableTest_ExternalPointerTableCompaction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_ExternalPointerTableCompaction_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_ExternalPointerTableCompaction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_ExternalPointerTableCompaction_Test_vtable {
        destroy: PointerTableTest_ExternalPointerTableCompaction_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_ExternalPointerTableCompaction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_ExternalPointerTableCompaction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_ExternalPointerTableCompaction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_ExternalPointerTableCompaction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::external_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space>);
        PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::ctor_ExternalPointerTable_ptr(
            space, table,
        );
        let _space = rt::guard(space);
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            kLastExternalTypeTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_eaa7(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            kLastExternalTypeTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate one more entry, which must end up on a new segment.
        let mut target_loc = PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            kLastExternalTypeTag,
        );
        let _target_loc = rt::guard(&raw mut target_loc);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.op_deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 1u");
        // Now perform compaction. Start compaction and mark all live entries.
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpNEImpl_T_T_425_f95b9(original_handle, *target_loc.op_deref());
        rt::check!(_cmp, V8_Fatal, c"original_handle != *target_loc");
        let _cmp = CmpEQImpl_DummyAddress_ref_usize(
            &raw const val2,
            ExternalPointerTable::Get(table, *target_loc.op_deref(), TagRange::new(kLastExternalTypeTag)),
        );
        rt::check!(_cmp, V8_Fatal, c"val2 == table.Get(*target_loc, kLastExternalTypeTag)");
    }
}

pub static PointerTableTest_ExternalPointerTableCompaction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_ExternalPointerTableCompaction_Test_test_info_() {
    *PointerTableTest_ExternalPointerTableCompaction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fc3c_4fc3c);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalPointerTableCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                113,
            ),
            __Cr_unique_ptr_fc3c_4fc3c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PointerTableTest_ExternalPointerTableCompaction_Test>>(
                    TestFactoryImpl::<PointerTableTest_ExternalPointerTableCompaction_Test>::internal_new_4148b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_ExternalPointerTableCompaction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableCompaction_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableCompaction_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test),
    pub delete: unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test),
    pub Setup:
        unsafe fn(*mut PointerTableTest_CppHeapPointerTableCompaction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_CppHeapPointerTableCompaction_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_CppHeapPointerTableCompaction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_CppHeapPointerTableCompaction_Test_vtable {
        destroy: PointerTableTest_CppHeapPointerTableCompaction_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_CppHeapPointerTableCompaction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_CppHeapPointerTableCompaction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_CppHeapPointerTableCompaction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_CppHeapPointerTableCompaction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::cpp_heap_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space>);
        PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::ctor(space, table);
        let _space = rt::guard(space);
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_5dd3(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate one more entry, which must end up on a new segment.
        let mut target_loc = PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _target_loc = rt::guard(&raw mut target_loc);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let original_handle = *target_loc.op_deref();
        // Simulate a sweep where dead_handle is dead (unmarked) and all other entries
        // are marked.
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
        );
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 1u");
        // Now perform compaction. Start compaction and mark all live entries.
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8 },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntrySize_8e0f6 },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db },
        >(PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
        );
        // Sweeping should now evacuate target_loc into the first segment and
        // deallocate the second segment.
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpNEImpl_T_T_425_f95b9(original_handle, *target_loc.op_deref());
        rt::check!(_cmp, V8_Fatal, c"original_handle != *target_loc");
        let _cmp = CmpEQImpl_DummyAddress_ref_usize(
            &raw const val2,
            CppHeapPointerTable::Get(
                table,
                *target_loc.op_deref(),
                TagRange::new(cpp_heap_pointer_tag::kFirstObjectWrappableTag),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"val2 == table.Get(*target_loc, CppHeapPointerTag::kFirstObjectWrappableTag)");
    }
}

pub static PointerTableTest_CppHeapPointerTableCompaction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_CppHeapPointerTableCompaction_Test_test_info_() {
    *PointerTableTest_CppHeapPointerTableCompaction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d48);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapPointerTableCompaction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_2d48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PointerTableTest_CppHeapPointerTableCompaction_Test>>(
                    TestFactoryImpl::<PointerTableTest_CppHeapPointerTableCompaction_Test>::internal_new_7c480(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_CppHeapPointerTableCompaction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableFieldInvalidation_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test),
    pub delete: unsafe fn(*mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test),
    pub Setup: unsafe fn(
        *mut PointerTableTest_CppHeapPointerTableFieldInvalidation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_vtable {
        destroy: PointerTableTest_CppHeapPointerTableFieldInvalidation_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_CppHeapPointerTableFieldInvalidation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_CppHeapPointerTableFieldInvalidation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_CppHeapPointerTableFieldInvalidation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::cpp_heap_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space>);
        PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::ctor(space, table);
        let _space = rt::guard(space);
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_5dd3(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate entry on second segment.
        let mut target_loc = PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _target_loc = rt::guard(&raw mut target_loc);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.op_deref();
        // Free slot 0 on first segment by marking the other handles.
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
        );
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 1u");
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8 },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntrySize_8e0f6 },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db },
        >(PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
        );
        // Invalidate the field pointing to target_loc before sweeping.
        CppHeapPointerTable_Space::NotifyCppHeapPointerFieldInvalidated(
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space),
            target_loc.get() as usize,
        );
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(handle_before_sweep, *target_loc.op_deref());
        rt::check!(_cmp, V8_Fatal, c"handle_before_sweep == *target_loc");
    }
}

pub static PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_test_info_() {
    *PointerTableTest_CppHeapPointerTableFieldInvalidation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_10e3_110e3);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapPointerTableFieldInvalidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                204,
            ),
            __Cr_unique_ptr_10e3_110e3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PointerTableTest_CppHeapPointerTableFieldInvalidation_Test>,
                >(TestFactoryImpl::<
                    PointerTableTest_CppHeapPointerTableFieldInvalidation_Test,
                >::internal_new_7e555());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_CppHeapPointerTableFieldInvalidation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test),
    pub delete: unsafe fn(*mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test),
    pub Setup: unsafe fn(
        *mut PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_vtable {
        destroy: PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::cpp_heap_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<CppHeapPointerTable, CppHeapPointerTable_Space>);
        PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::ctor(space, table);
        let _space = rt::guard(space);
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 = rt::scoped(PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        ));
        let _dead_handle2 = rt::scoped(PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_5dd3(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate two entries on second segment.
        let mut target_loc_null = PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _target_loc_null = rt::guard(&raw mut target_loc_null);
        let mut target_loc_valid = PointerTableTest::AllocateEntry_8e7e(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            cpp_heap_pointer_tag::kFirstObjectWrappableTag,
        );
        let _target_loc_valid = rt::guard(&raw mut target_loc_valid);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc_null.op_deref(),
            target_loc_null.get() as usize,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc_valid.op_deref(),
            target_loc_valid.get() as usize,
        );
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 2u");
        // Start compaction and mark all live entries, creating evacuation entries.
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8 },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntrySize_8e0f6 },
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db },
        >(PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            &raw const handles,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc_null.op_deref(),
            target_loc_null.get() as usize,
        );
        CppHeapPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            *target_loc_valid.op_deref(),
            target_loc_valid.get() as usize,
        );
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.op_deref() = kNullCppHeapPointerHandle;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*vector_unique_ptr_u32::op_index(&raw mut handles, 0)).op_deref();
        *target_loc_valid.op_deref() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        CppHeapPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<CppHeapPointerTable, CppHeapPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(kNullCppHeapPointerHandle, *target_loc_null.op_deref());
        rt::check!(_cmp, V8_Fatal, c"kNullCppHeapPointerHandle == *target_loc_null");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(pre_frontier_handle, *target_loc_valid.op_deref());
        rt::check!(_cmp, V8_Fatal, c"pre_frontier_handle == *target_loc_valid");
        let _cmp = CmpEQImpl_DummyAddress_ref_usize(
            &raw const val1,
            CppHeapPointerTable::Get(
                table,
                *target_loc_valid.op_deref(),
                TagRange::new(cpp_heap_pointer_tag::kFirstObjectWrappableTag),
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"val1 == table.Get(*target_loc_valid, CppHeapPointerTag::kFirstObjectWrappableTag)"
        );
    }
}

pub static PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_test_info_() {
    *PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4dc6_b4dc6);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CppHeapPointerTableHandleOverwriteBailouts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                254,
            ),
            __Cr_unique_ptr_4dc6_b4dc6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test>,
                >(TestFactoryImpl::<
                    PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test,
                >::internal_new_ab0b9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_CppHeapPointerTableHandleOverwriteBailouts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_ExternalPointerTableFieldInvalidation_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_ExternalPointerTableFieldInvalidation_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test),
    pub delete: unsafe fn(*mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test),
    pub Setup: unsafe fn(
        *mut PointerTableTest_ExternalPointerTableFieldInvalidation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_ExternalPointerTableFieldInvalidation_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_ExternalPointerTableFieldInvalidation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_ExternalPointerTableFieldInvalidation_Test_vtable {
        destroy: PointerTableTest_ExternalPointerTableFieldInvalidation_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_ExternalPointerTableFieldInvalidation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_ExternalPointerTableFieldInvalidation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_ExternalPointerTableFieldInvalidation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_ExternalPointerTableFieldInvalidation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::external_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space>);
        PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::ctor_ExternalPointerTable_ptr(
            space, table,
        );
        let _space = rt::guard(space);
        let val = DummyAddress::new();
        // Allocate one entry that will be dead (unmarked) to leave a free slot in the
        // first segment.
        let _dead_handle = rt::scoped(PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            kLastExternalTypeTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_eaa7(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            kLastExternalTypeTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate entry on second segment.
        let mut target_loc = PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val),
            kLastExternalTypeTag,
        );
        let _target_loc = rt::guard(&raw mut target_loc);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let handle_before_sweep = *target_loc.op_deref();
        // Free slot 0 on first segment by marking the other handles.
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 1u");
        // Start compaction and mark all live entries, creating an evacuation entry
        // for target_loc.
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc.op_deref(),
            target_loc.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        // Invalidate the field pointing to target_loc before sweeping.
        ExternalPointerTable_Space::NotifyExternalPointerFieldInvalidated(
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space),
            target_loc.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        // Sweeping should abort evacuation of target_loc because its field was
        // invalidated.
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        // Because target_loc evacuation bailed out, its old entry on segment 2 is
        // dead and segment 2 is deallocated.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(handle_before_sweep, *target_loc.op_deref());
        rt::check!(_cmp, V8_Fatal, c"handle_before_sweep == *target_loc");
    }
}

pub static PointerTableTest_ExternalPointerTableFieldInvalidation_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_ExternalPointerTableFieldInvalidation_Test_test_info_() {
    *PointerTableTest_ExternalPointerTableFieldInvalidation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a880);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalPointerTableFieldInvalidation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_a880::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PointerTableTest_ExternalPointerTableFieldInvalidation_Test>,
                >(TestFactoryImpl::<
                    PointerTableTest_ExternalPointerTableFieldInvalidation_Test,
                >::internal_new_6c792());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_ExternalPointerTableFieldInvalidation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test {
    pub base: PointerTableTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_vtable {
    pub destroy: unsafe fn(*mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test),
    pub delete: unsafe fn(*mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test),
    pub SetUp: unsafe fn(*mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test),
    pub TearDown: unsafe fn(*mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test),
    pub TestBody: unsafe fn(*mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test),
    pub Setup: unsafe fn(
        *mut PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_VTABLE: rt::Const<(
    rt::VTable<PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_vtable {
        destroy: PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test::dtor,
        delete: |p0| unsafe {
            PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PointerTableTest::ctor(this as *mut PointerTableTest);
        *(this as *mut *const rt::Table) =
            &raw const PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let table =
            Isolate::external_pointer_table(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        rt::local!(space, PointerTableTest_SpaceScope<ExternalPointerTable, ExternalPointerTable_Space>);
        PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::ctor_ExternalPointerTable_ptr(
            space, table,
        );
        let _space = rt::guard(space);
        let val1 = DummyAddress::new();
        let val2 = DummyAddress::new();
        // Allocate two entries that will be dead (unmarked) to leave free slots in
        // the first segment.
        let _dead_handle1 = rt::scoped(PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            kLastExternalTypeTag,
        ));
        let _dead_handle2 = rt::scoped(PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            kLastExternalTypeTag,
        ));
        let mut handles = rt::room!(vector_unique_ptr_u32);
        PointerTableTest::FillFirstSegment_eaa7(
            &raw mut handles,
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val1),
            kLastExternalTypeTag,
        );
        let _handles = rt::guard(&raw mut handles);
        // Allocate two entries on second segment.
        let mut target_loc_null = PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            kLastExternalTypeTag,
        );
        let _target_loc_null = rt::guard(&raw mut target_loc_null);
        let mut target_loc_valid = PointerTableTest::AllocateEntry_2f0d(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            DummyAddress::to_usize(&raw const val2),
            kLastExternalTypeTag,
        );
        let _target_loc_valid = rt::guard(&raw mut target_loc_valid);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        // Free slots 0 and 1 on first segment by marking the other handles.
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc_null.op_deref(),
            target_loc_null.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc_valid.op_deref(),
            target_loc_valid.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == space->NumSegmentsForTesting()");
        let _cmp = CmpGEImpl_u32_u32(
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::freelist_length(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"space->freelist_length() >= 2u");
        // Start compaction and mark all live entries, creating evacuation entries.
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StartCompactingIfNeeded::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_12022 },
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
            as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>);
        rt::check!(
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::IsCompacting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *const CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>
            ),
            V8_Fatal,
            c"space->IsCompacting()"
        );
        PointerTableTest::MarkAll_ExternalPointerTable_ref(
            this as *mut PointerTableTest,
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            &raw const handles,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc_null.op_deref(),
            target_loc_null.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        ExternalPointerTable::Mark(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            *target_loc_valid.op_deref(),
            target_loc_valid.get() as usize,
            TagRange::new(kLastExternalTypeTag),
        );
        // Simulate mutator overwriting handles after evacuation entries were created:
        // 1. Overwrite with null handle.
        *target_loc_null.op_deref() = kNullExternalPointerHandle;
        // 2. Overwrite with a valid handle below the compaction frontier (from
        // segment 1).
        let pre_frontier_handle = *(*vector_unique_ptr_u32::op_index(&raw mut handles, 0)).op_deref();
        *target_loc_valid.op_deref() = pre_frontier_handle;
        // Sweeping should detect the overwritten handles and bail out of evacuating
        // both entries.
        ExternalPointerTable::SweepAndCompact(
            table,
            PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::get(space),
            Isolate::counters(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::NumSegmentsForTesting(
                PointerTableTest_SpaceScope::<ExternalPointerTable, ExternalPointerTable_Space>::op_arrow(space)
                    as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == space->NumSegmentsForTesting()");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(kNullExternalPointerHandle, *target_loc_null.op_deref());
        rt::check!(_cmp, V8_Fatal, c"kNullExternalPointerHandle == *target_loc_null");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(pre_frontier_handle, *target_loc_valid.op_deref());
        rt::check!(_cmp, V8_Fatal, c"pre_frontier_handle == *target_loc_valid");
        let _cmp = CmpEQImpl_DummyAddress_ref_usize(
            &raw const val1,
            ExternalPointerTable::Get(table, *target_loc_valid.op_deref(), TagRange::new(kLastExternalTypeTag)),
        );
        rt::check!(_cmp, V8_Fatal, c"val1 == table.Get(*target_loc_valid, kLastExternalTypeTag)");
    }
}

pub static PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_test_info_() {
    *PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf9f);
        string::ctor_0(t_1.p(), c"PointerTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalPointerTableHandleOverwriteBailouts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_PointerTableTest(),
            SuiteApiResolver::<PointerTableTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                366,
            ),
            SuiteApiResolver::<PointerTableTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/pointer-table-unittest.cc".as_ptr(),
                366,
            ),
            unique_ptr_cf9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test>,
                >(TestFactoryImpl::<
                    PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test,
                >::internal_new_043d3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PointerTableTest_ExternalPointerTableHandleOverwriteBailouts_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PointerTableTest::dtor(this as *mut PointerTableTest); }
}
