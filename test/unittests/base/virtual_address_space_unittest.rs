// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/virtual-address-space-unittest.cc

use crate::include::v8_platform::{
    IsSubset, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpace_vtable, page_permissions,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_833c_a833c, __Cr_unique_ptr_98e5_f98e5, __Cr_unique_ptr_b54b_6b54b, make_unique_T_712,
    unique_ptr_3fd9, unique_ptr_VirtualAddressSpace, unique_ptr_d059,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::string::{basic_string, strstr_i8_ptr_i8_ptr_f5909};
use crate::lib::string_view::basic_string_view;
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::macros::IsAligned_usize_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::platform_linux::{MemoryRegion, SignalSafeMapsParser};
use crate::src::base::virtual_address_space::{kNullAddress, kNullAddress_};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_usize, CmpHelperLT_usize_usize,
    internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_gtest_random_seed, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

pub const KB: usize = 1024;

pub const MB: usize = KB * 1024;

pub unsafe fn TestRandomPageAddressGeneration(space: *mut VirtualAddressSpace) {
    ((**(space as *const *const VirtualAddressSpace_vtable)).SetRandomSeed)(
        space,
        *FLAGS_gtest_random_seed.p() as isize,
    );
    for _ in 0..10i32 {
        let addr: usize = ((**(space as *const *const VirtualAddressSpace_vtable)).RandomPageAddress)(space);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"addr".as_ptr(),
                c"space->base()".as_ptr(),
                &raw const addr,
                &VirtualAddressSpace::base(space),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"addr".as_ptr(),
                c"space->base() + space->size()".as_ptr(),
                &raw const addr,
                &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub unsafe fn TestBasicPageAllocation(space: *mut VirtualAddressSpace) {
    // Allocation sizes in KB.
    let mut allocations = vector_ElementOfImplCorpusType::new();
    let _allocations = rt::guard(&raw mut allocations);
    let alignment = VirtualAddressSpace::allocation_granularity(space);
    let mut i: usize = 0;
    while i < rt::len(TestBasicPageAllocation_allocation_sizes.p()) {
        'next: {
            let size = (*(TestBasicPageAllocation_allocation_sizes.p() as *const usize).add(i)).wrapping_mul(KB);
            if !IsAligned_usize_usize(size, VirtualAddressSpace::allocation_granularity(space)) {
                break 'next;
            }
            let allocation: usize = ((**(space as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
                space,
                VirtualAddressSpace::kNoHint,
                size,
                alignment,
                page_permissions::kReadWrite,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"allocation".as_ptr(),
                    kNullAddress_.p(),
                    &raw const allocation,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_usize_usize(
                    &raw mut gtest_ar,
                    c"allocation".as_ptr(),
                    c"space->base()".as_ptr(),
                    &raw const allocation,
                    &VirtualAddressSpace::base(space),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_usize_usize(
                    &raw mut gtest_ar,
                    c"allocation".as_ptr(),
                    c"space->base() + space->size()".as_ptr(),
                    &raw const allocation,
                    &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut allocations, allocation);
            // Memory must be writable
            *(allocation as *mut usize) = size;
        }
        i = i.wrapping_add(1);
    }
    // Windows has an allocation granularity of 64KB and macOS could have 16KB, so
    // we won't necessarily have managed to obtain all allocations, but we
    // should've gotten all that are >= 64KB.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperGE_usize_usize(
            &raw mut gtest_ar,
            c"allocations.size()".as_ptr(),
            c"11UL".as_ptr(),
            &vector_ElementOfImplCorpusType::size(&raw const allocations),
            &11,
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    57,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
    for allocation in rt::values(
        vector_ElementOfImplCorpusType::begin(&raw mut allocations).__i_,
        vector_ElementOfImplCorpusType::end(&raw mut allocations).__i_,
    ) {
        // ... and readable
        let size = *(allocation as *mut usize);
        ((**(space as *const *const VirtualAddressSpace_vtable)).FreePages)(space, allocation, size);
    }
}

/// Allocation sizes in KB.
pub static TestBasicPageAllocation_allocation_sizes: rt::Const<[usize; 21]> =
    rt::Const::new([4, 8, 12, 16, 32, 64, 128, 256, 512, 768, 1024, 768, 512, 256, 128, 64, 32, 16, 12, 8, 4]);

pub unsafe fn TestPageAllocationAlignment(space: *mut VirtualAddressSpace) {
    // In multiples of the allocation_granularity.
    let size = VirtualAddressSpace::allocation_granularity(space);
    let mut i: usize = 0;
    while i < rt::len(TestPageAllocationAlignment_alignments.p()) {
        let alignment = (*(TestPageAllocationAlignment_alignments.p() as *const usize).add(i))
            .wrapping_mul(VirtualAddressSpace::allocation_granularity(space));
        let allocation: usize = ((**(space as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            space,
            VirtualAddressSpace::kNoHint,
            size,
            alignment,
            page_permissions::kReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"allocation".as_ptr(),
                kNullAddress_.p(),
                &raw const allocation,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsAligned_usize_usize(allocation, alignment)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        78,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsAligned(allocation, alignment)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_usize_usize(
                &raw mut gtest_ar,
                c"allocation".as_ptr(),
                c"space->base()".as_ptr(),
                &raw const allocation,
                &VirtualAddressSpace::base(space),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"allocation".as_ptr(),
                c"space->base() + space->size()".as_ptr(),
                &raw const allocation,
                &VirtualAddressSpace::base(space).wrapping_add(VirtualAddressSpace::size(space)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        ((**(space as *const *const VirtualAddressSpace_vtable)).FreePages)(space, allocation, size);
        i = i.wrapping_add(1);
    }
}

/// In multiples of the allocation_granularity.
pub static TestPageAllocationAlignment_alignments: rt::Const<[usize; 7]> = rt::Const::new([1, 2, 4, 8, 16, 32, 64]);

pub unsafe fn TestParentSpaceCannotAllocateInChildSpace(
    parent: *mut VirtualAddressSpace,
    child: *mut VirtualAddressSpace,
) {
    ((**(child as *const *const VirtualAddressSpace_vtable)).SetRandomSeed)(
        child,
        *FLAGS_gtest_random_seed.p() as isize,
    );
    let chunksize = VirtualAddressSpace::allocation_granularity(parent);
    let alignment = chunksize;
    let start = VirtualAddressSpace::base(child);
    let end = start.wrapping_add(VirtualAddressSpace::size(child));
    for _ in 0..10i32 {
        let hint: usize = ((**(child as *const *const VirtualAddressSpace_vtable)).RandomPageAddress)(child);
        let allocation: usize = ((**(parent as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            parent,
            hint,
            chunksize,
            alignment,
            page_permissions::kNoAccess,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"allocation".as_ptr(),
                kNullAddress_.p(),
                &raw const allocation,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(allocation < start || allocation >= end),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        100,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"allocation < start || allocation >= end".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        ((**(parent as *const *const VirtualAddressSpace_vtable)).FreePages)(parent, allocation, chunksize);
    }
}

pub unsafe fn TestSharedPageAllocation(space: *mut VirtualAddressSpace) {
    let size: usize = 2usize.wrapping_mul(VirtualAddressSpace::allocation_granularity(space));
    let mut handle = OS::CreateSharedMemoryHandleForTesting(size);
    if !handle.base.base.base.base.base.__Cr_has_value_const_bef97() {
        return;
    }
    let mapping1: usize = ((**(space as *const *const VirtualAddressSpace_vtable)).AllocateSharedPages)(
        space,
        VirtualAddressSpace::kNoHint,
        size,
        page_permissions::kReadWrite,
        rt::same_bytes(*__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_op_deref_67575(&raw mut handle)),
        0,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
            &raw mut gtest_ar,
            c"kNullAddress".as_ptr(),
            c"mapping1".as_ptr(),
            kNullAddress_.p(),
            &raw const mapping1,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    116,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
    let mapping2: usize = ((**(space as *const *const VirtualAddressSpace_vtable)).AllocateSharedPages)(
        space,
        VirtualAddressSpace::kNoHint,
        size,
        page_permissions::kReadWrite,
        rt::same_bytes(*__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_op_deref_67575(&raw mut handle)),
        0,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
            &raw mut gtest_ar,
            c"kNullAddress".as_ptr(),
            c"mapping2".as_ptr(),
            kNullAddress_.p(),
            &raw const mapping2,
        );
        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_6, AssertHelper);
                Message::ctor(t_4.p());
                let a_5 = t_4.live() as *const Message;
                AssertHelper::ctor(
                    t_6.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    120,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_6.live(), a_5);
            }
            return;
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
            &raw mut gtest_ar,
            c"mapping1".as_ptr(),
            c"mapping2".as_ptr(),
            &raw const mapping1,
            &raw const mapping2,
        );
        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_7, Message);
                rt::temp!(t_9, AssertHelper);
                Message::ctor(t_7.p());
                let a_8 = t_7.live() as *const Message;
                AssertHelper::ctor(
                    t_9.p(),
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    121,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
            return;
        }
    }
    let value: i32 = 0x42;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"*reinterpret_cast<int*>(mapping2)".as_ptr(),
            &0,
            mapping2 as *mut i32,
        );
        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_10, Message);
                rt::temp!(t_12, AssertHelper);
                Message::ctor(t_10.p());
                let a_11 = t_10.live() as *const Message;
                AssertHelper::ctor(
                    t_12.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    124,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_12.live(), a_11);
            }
        }
    }
    *(mapping1 as *mut i32) = value;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(
            &raw mut gtest_ar,
            c"value".as_ptr(),
            c"*reinterpret_cast<int*>(mapping2)".as_ptr(),
            &raw const value,
            mapping2 as *mut i32,
        );
        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_13, Message);
                rt::temp!(t_15, AssertHelper);
                Message::ctor(t_13.p());
                let a_14 = t_13.live() as *const Message;
                AssertHelper::ctor(
                    t_15.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    126,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_15.live(), a_14);
            }
        }
    }
    ((**(space as *const *const VirtualAddressSpace_vtable)).FreeSharedPages)(space, mapping1, size);
    ((**(space as *const *const VirtualAddressSpace_vtable)).FreeSharedPages)(space, mapping2, size);
    OS::DestroySharedMemoryHandle(*__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_op_deref_67575(&raw mut handle));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestPagePermissionSubsets_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test),
    pub SetUp: unsafe fn(*mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test),
    pub TearDown: unsafe fn(*mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test),
    pub TestBody: unsafe fn(*mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test),
    pub Setup: unsafe fn(
        *mut VirtualAddressSpaceTest_TestPagePermissionSubsets_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_vtable {
        destroy: VirtualAddressSpaceTest_TestPagePermissionSubsets_Test::dtor,
        delete: |p0| unsafe {
            VirtualAddressSpaceTest_TestPagePermissionSubsets_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VirtualAddressSpaceTest_TestPagePermissionSubsets_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VirtualAddressSpaceTest_TestPagePermissionSubsets_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kNoAccess = page_permissions::kNoAccess;
        let kRead = page_permissions::kRead;
        let kReadWrite = page_permissions::kReadWrite;
        let kReadWriteExecute = page_permissions::kReadWriteExecute;
        let kReadExecute = page_permissions::kReadExecute;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kNoAccess, kNoAccess)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kNoAccess)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kRead, kNoAccess)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kNoAccess)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWrite, kNoAccess)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kNoAccess)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWriteExecute, kNoAccess)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kNoAccess)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadExecute, kNoAccess)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kNoAccess)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kNoAccess, kRead)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kRead)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kRead, kRead)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        148,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kRead)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWrite, kRead)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        149,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kRead)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWriteExecute, kRead)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kRead)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadExecute, kRead)),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kRead)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kNoAccess, kReadWrite)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadWrite)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kRead, kReadWrite)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        154,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadWrite)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWrite, kReadWrite)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, basic_string<i8>);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadWrite)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWriteExecute, kReadWrite)),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, basic_string<i8>);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadWrite)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadExecute, kReadWrite)),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadWrite)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kNoAccess, kReadWriteExecute)),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadWriteExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kRead, kReadWriteExecute)),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_68, basic_string<i8>);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_68.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadWriteExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_68.live()
                        }),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWrite, kReadWriteExecute)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_72, basic_string<i8>);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_72.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadWriteExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_72.live()
                        }),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWriteExecute, kReadWriteExecute)),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_76, basic_string<i8>);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_76.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadWriteExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_76.live()
                        }),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadExecute, kReadWriteExecute)),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_80, basic_string<i8>);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_80.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadWriteExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_80.live()
                        }),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kNoAccess, kReadExecute)),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_81, Message);
                    rt::temp!(t_84, basic_string<i8>);
                    rt::temp!(t_83, AssertHelper);
                    Message::ctor(t_81.p());
                    let a_82 = t_81.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_83.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_84.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kNoAccess, kReadExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_84.live()
                        }),
                    );
                    AssertHelper::op_assign(t_83.live(), a_82);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kRead, kReadExecute)),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_88, basic_string<i8>);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_88.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kRead, kReadExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_88.live()
                        }),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWrite, kReadExecute)),
                expected_result: false,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_92, basic_string<i8>);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_92.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWrite, kReadExecute)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_92.live()
                        }),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadWriteExecute, kReadExecute)),
                expected_result: false,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, basic_string<i8>);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadWriteExecute, kReadExecute)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubset(kReadExecute, kReadExecute)),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubset(kReadExecute, kReadExecute)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_test_info_() {
    *VirtualAddressSpaceTest_TestPagePermissionSubsets_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d059);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestPagePermissionSubsets".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    134,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_d059::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VirtualAddressSpaceTest_TestPagePermissionSubsets_Test>>(
                    TestFactoryImpl::<VirtualAddressSpaceTest_TestPagePermissionSubsets_Test>::internal_new_97dd2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VirtualAddressSpaceTest_TestPagePermissionSubsets_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestRootSpace_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestRootSpace_Test_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test),
    pub SetUp: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test),
    pub TearDown: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test),
    pub TestBody: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test),
    pub Setup: unsafe fn(*mut VirtualAddressSpaceTest_TestRootSpace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VirtualAddressSpaceTest_TestRootSpace_Test_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTest_TestRootSpace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTest_TestRootSpace_Test_vtable {
        destroy: VirtualAddressSpaceTest_TestRootSpace_Test::dtor,
        delete: |p0| unsafe {
            VirtualAddressSpaceTest_TestRootSpace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VirtualAddressSpaceTest_TestRootSpace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VirtualAddressSpaceTest_TestRootSpace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(rootspace, crate::src::base::virtual_address_space::VirtualAddressSpace);
        crate::src::base::virtual_address_space::VirtualAddressSpace::ctor(rootspace);
        TestRandomPageAddressGeneration(&raw mut (*rootspace).base.base);
        TestBasicPageAllocation(&raw mut (*rootspace).base.base);
        TestPageAllocationAlignment(&raw mut (*rootspace).base.base);
        TestSharedPageAllocation(&raw mut (*rootspace).base.base);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VirtualAddressSpaceTest_TestRootSpace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VirtualAddressSpaceTest_TestRootSpace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VirtualAddressSpaceTest_TestRootSpace_Test_test_info_() {
    *VirtualAddressSpaceTest_TestRootSpace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b54b_6b54b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestRootSpace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                172,
            ),
            __Cr_unique_ptr_b54b_6b54b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VirtualAddressSpaceTest_TestRootSpace_Test>>(
                    TestFactoryImpl::<VirtualAddressSpaceTest_TestRootSpace_Test>::internal_new_80461(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VirtualAddressSpaceTest_TestRootSpace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestSubspace_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestSubspace_Test_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test),
    pub SetUp: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test),
    pub TearDown: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test),
    pub TestBody: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test),
    pub Setup: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VirtualAddressSpaceTest_TestSubspace_Test_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTest_TestSubspace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTest_TestSubspace_Test_vtable {
        destroy: VirtualAddressSpaceTest_TestSubspace_Test::dtor,
        delete: |p0| unsafe {
            VirtualAddressSpaceTest_TestSubspace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VirtualAddressSpaceTest_TestSubspace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VirtualAddressSpaceTest_TestSubspace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kSubspaceSize: usize = 32 * MB;
        let kSubSubspaceSize: usize = 16 * MB;
        rt::local!(rootspace, crate::src::base::virtual_address_space::VirtualAddressSpace);
        crate::src::base::virtual_address_space::VirtualAddressSpace::ctor(rootspace);
        if !crate::src::base::virtual_address_space::VirtualAddressSpace::CanAllocateSubspaces(rootspace) {
            return;
        }
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        let mut subspace = crate::src::base::virtual_address_space::VirtualAddressSpace::AllocateSubspace(
            rootspace,
            VirtualAddressSpace::kNoHint,
            kSubspaceSize,
            subspace_alignment,
            page_permissions::kReadWrite,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let _subspace = rt::guard(&raw mut subspace);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_ac0b3::<VirtualAddressSpace>(subspace),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        192,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subspace".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"subspace->base()".as_ptr(),
                kNullAddress_.p(),
                &VirtualAddressSpace::base(subspace.op_arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSubspaceSize".as_ptr(),
                c"subspace->size()".as_ptr(),
                &raw const kSubspaceSize,
                &VirtualAddressSpace::size(subspace.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"PagePermissions::kReadWrite".as_ptr(),
                c"subspace->max_page_permissions()".as_ptr(),
                &page_permissions::kReadWrite,
                &VirtualAddressSpace::max_page_permissions(subspace.op_arrow()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        TestRandomPageAddressGeneration(subspace.get());
        TestBasicPageAllocation(subspace.get());
        TestPageAllocationAlignment(subspace.get());
        TestParentSpaceCannotAllocateInChildSpace(&raw mut (*rootspace).base.base, subspace.get());
        TestSharedPageAllocation(subspace.get());
        // Test sub-subspaces
        let this_14 = subspace.op_arrow();
        if !((**(this_14 as *const *const VirtualAddressSpace_vtable)).CanAllocateSubspaces)(this_14) {
            return;
        }
        let subsubspace_alignment = VirtualAddressSpace::allocation_granularity(subspace.op_arrow());
        let this_15 = subspace.op_arrow();
        let mut subsubspace: unique_ptr_VirtualAddressSpace =
            ((**(this_15 as *const *const VirtualAddressSpace_vtable)).AllocateSubspace)(
                this_15,
                VirtualAddressSpace::kNoHint,
                kSubSubspaceSize,
                subsubspace_alignment,
                page_permissions::kReadWrite,
                rt::same_bytes(__Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)),
                rt::same_bytes(__Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt)),
            );
        let _subsubspace = rt::guard(&raw mut subsubspace);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_ac0b3::<VirtualAddressSpace>(subsubspace),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subsubspace".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"subsubspace->base()".as_ptr(),
                kNullAddress_.p(),
                &VirtualAddressSpace::base(subsubspace.op_arrow()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSubSubspaceSize".as_ptr(),
                c"subsubspace->size()".as_ptr(),
                &raw const kSubSubspaceSize,
                &VirtualAddressSpace::size(subsubspace.op_arrow()),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"PagePermissions::kReadWrite".as_ptr(),
                c"subsubspace->max_page_permissions()".as_ptr(),
                &page_permissions::kReadWrite,
                &VirtualAddressSpace::max_page_permissions(subsubspace.op_arrow()),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        TestRandomPageAddressGeneration(subsubspace.get());
        TestBasicPageAllocation(subsubspace.get());
        TestPageAllocationAlignment(subsubspace.get());
        TestParentSpaceCannotAllocateInChildSpace(subspace.get(), subsubspace.get());
        TestSharedPageAllocation(subsubspace.get());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const VirtualAddressSpaceTest_TestSubspace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VirtualAddressSpaceTest_TestSubspace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VirtualAddressSpaceTest_TestSubspace_Test_test_info_() {
    *VirtualAddressSpaceTest_TestSubspace_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3fd9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestSubspace".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        181,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    181,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    181,
                ),
                unique_ptr_3fd9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<VirtualAddressSpaceTest_TestSubspace_Test>>(
                        TestFactoryImpl::<VirtualAddressSpaceTest_TestSubspace_Test>::internal_new_0d0dc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl VirtualAddressSpaceTest_TestSubspace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestEmulatedSubspace_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestEmulatedSubspace_Test_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test),
    pub SetUp: unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test),
    pub TearDown: unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test),
    pub TestBody: unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test),
    pub Setup:
        unsafe fn(*mut VirtualAddressSpaceTest_TestEmulatedSubspace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VirtualAddressSpaceTest_TestEmulatedSubspace_Test_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTest_TestEmulatedSubspace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTest_TestEmulatedSubspace_Test_vtable {
        destroy: VirtualAddressSpaceTest_TestEmulatedSubspace_Test::dtor,
        delete: |p0| unsafe {
            VirtualAddressSpaceTest_TestEmulatedSubspace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VirtualAddressSpaceTest_TestEmulatedSubspace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VirtualAddressSpaceTest_TestEmulatedSubspace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kSubspaceSize: usize = 32 * MB;
        // Size chosen so page allocation tests will obtain pages in both the mapped
        // and the unmapped region.
        let kSubspaceMappedSize: usize = 1 * MB;
        rt::local!(rootspace, crate::src::base::virtual_address_space::VirtualAddressSpace);
        crate::src::base::virtual_address_space::VirtualAddressSpace::ctor(rootspace);
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsAligned_usize_usize(
                    kSubspaceMappedSize,
                    VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsAligned(kSubspaceMappedSize, rootspace.allocation_granularity())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut reservation = kNullAddress;
        for _ in 0..10i32 {
            // Reserve the full size first at a random address, then free it again to
            // ensure that there's enough free space behind the final reservation.
            let mut hint = crate::src::base::virtual_address_space::VirtualAddressSpace::RandomPageAddress(rootspace);
            reservation = crate::src::base::virtual_address_space::VirtualAddressSpace::AllocatePages(
                rootspace,
                hint,
                kSubspaceSize,
                VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base),
                page_permissions::kNoAccess,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                    &raw mut gtest_ar,
                    c"kNullAddress".as_ptr(),
                    c"reservation".as_ptr(),
                    kNullAddress_.p(),
                    &raw const reservation,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            240,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
            }
            hint = reservation;
            crate::src::base::virtual_address_space::VirtualAddressSpace::FreePages(
                rootspace,
                reservation,
                kSubspaceSize,
            );
            reservation = crate::src::base::virtual_address_space::VirtualAddressSpace::AllocatePages(
                rootspace,
                hint,
                kSubspaceMappedSize,
                subspace_alignment,
                page_permissions::kNoAccess,
            );
            if reservation == hint {
                break;
            } else {
                crate::src::base::virtual_address_space::VirtualAddressSpace::FreePages(
                    rootspace,
                    reservation,
                    kSubspaceMappedSize,
                );
                reservation = kNullAddress;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"reservation".as_ptr(),
                kNullAddress_.p(),
                &raw const reservation,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
        }
        rt::local!(subspace, EmulatedVirtualAddressSubspace);
        EmulatedVirtualAddressSubspace::ctor(
            subspace,
            &raw mut (*rootspace).base.base,
            reservation,
            kSubspaceMappedSize,
            kSubspaceSize,
        );
        let _subspace = rt::guard(subspace);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"reservation".as_ptr(),
                c"subspace.base()".as_ptr(),
                &raw const reservation,
                &VirtualAddressSpace::base(subspace as *const VirtualAddressSpace),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSubspaceSize".as_ptr(),
                c"subspace.size()".as_ptr(),
                &raw const kSubspaceSize,
                &VirtualAddressSpace::size(subspace as *const VirtualAddressSpace),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"rootspace.max_page_permissions()".as_ptr(),
                c"subspace.max_page_permissions()".as_ptr(),
                &VirtualAddressSpace::max_page_permissions(&raw const (*rootspace).base.base),
                &VirtualAddressSpace::max_page_permissions(subspace as *const VirtualAddressSpace),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        TestRandomPageAddressGeneration(subspace as *mut VirtualAddressSpace);
        TestBasicPageAllocation(subspace as *mut VirtualAddressSpace);
        TestPageAllocationAlignment(subspace as *mut VirtualAddressSpace);
        // An emulated subspace does *not* guarantee that the parent space cannot
        // allocate pages in it, so no TestParentSpaceCannotAllocateInChildSpace.
        TestSharedPageAllocation(subspace as *mut VirtualAddressSpace);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const VirtualAddressSpaceTest_TestEmulatedSubspace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static VirtualAddressSpaceTest_TestEmulatedSubspace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VirtualAddressSpaceTest_TestEmulatedSubspace_Test_test_info_() {
    *VirtualAddressSpaceTest_TestEmulatedSubspace_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_98e5_f98e5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestEmulatedSubspace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                221,
            ),
            __Cr_unique_ptr_98e5_f98e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VirtualAddressSpaceTest_TestEmulatedSubspace_Test>>(
                    TestFactoryImpl::<VirtualAddressSpaceTest_TestEmulatedSubspace_Test>::internal_new_cf3f4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VirtualAddressSpaceTest_TestEmulatedSubspace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Test uses SignalSafeMapsParser, which is only available on Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestSubspaceNaming_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestSubspaceNaming_Test_vtable {
    pub destroy: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test),
    pub delete: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test),
    pub SetUp: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test),
    pub TearDown: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test),
    pub TestBody: unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test),
    pub Setup:
        unsafe fn(*mut VirtualAddressSpaceTest_TestSubspaceNaming_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static VirtualAddressSpaceTest_TestSubspaceNaming_Test_VTABLE: rt::Const<(
    rt::VTable<VirtualAddressSpaceTest_TestSubspaceNaming_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VirtualAddressSpaceTest_TestSubspaceNaming_Test_vtable {
        destroy: VirtualAddressSpaceTest_TestSubspaceNaming_Test::dtor,
        delete: |p0| unsafe {
            VirtualAddressSpaceTest_TestSubspaceNaming_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: VirtualAddressSpaceTest_TestSubspaceNaming_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl VirtualAddressSpaceTest_TestSubspaceNaming_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kSubspaceSize: usize = 32 * MB;
        rt::local!(rootspace, crate::src::base::virtual_address_space::VirtualAddressSpace);
        crate::src::base::virtual_address_space::VirtualAddressSpace::ctor(rootspace);
        if !crate::src::base::virtual_address_space::VirtualAddressSpace::CanAllocateSubspaces(rootspace) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    275,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let subspace_alignment = VirtualAddressSpace::allocation_granularity(&raw const (*rootspace).base.base);
        let mut subspace = crate::src::base::virtual_address_space::VirtualAddressSpace::AllocateSubspace(
            rootspace,
            VirtualAddressSpace::kNoHint,
            kSubspaceSize,
            subspace_alignment,
            page_permissions::kReadWrite,
            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
            __Cr_optional_15d95::<SharedMemoryHandle>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let _subspace = rt::guard(&raw mut subspace);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_ac0b3::<VirtualAddressSpace>(subspace),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        281,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"subspace".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        rt::local!(kName, basic_string<i8>);
        <basic_string<i8>>::ctor_0(kName, c"v8-test-subspace".as_ptr(), rt::zeroed!(allocator<i8>));
        let _kName = rt::guard(kName);
        let this_8 = subspace.op_arrow();
        if !((**(this_8 as *const *const VirtualAddressSpace_vtable)).SetName)(this_8, kName) {
            {
                rt::temp!(t_9, Message);
                rt::temp!(t_11, AssertHelper);
                Message::ctor(t_9.p());
                let a_10 = Message::op_shl_i8_array_ref::<36>(
                    t_9.live(),
                    c"Memory region naming not supported.".as_ptr() as *const [i8; 36],
                ) as *const Message;
                AssertHelper::ctor(
                    t_11.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                    285,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_11.live(), a_10);
            }
            return;
        }
        let page_size = VirtualAddressSpace::page_size(subspace.op_arrow());
        let has_name = VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda::call(
                        &raw const has_name,
                        VirtualAddressSpace::base(subspace.op_arrow()),
                        kName,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(subspace->base(), kName)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda::call(
                        &raw const has_name,
                        VirtualAddressSpace::base(subspace.op_arrow())
                            .wrapping_add(VirtualAddressSpace::size(subspace.op_arrow()))
                            .wrapping_sub(1),
                        kName,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        302,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(subspace->base() + subspace->size() - 1, kName)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Allocate a page and check that it has the correct name.
        let this_20 = subspace.op_arrow();
        let page: usize = ((**(this_20 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            this_20,
            VirtualAddressSpace::kNoHint,
            page_size,
            page_size,
            page_permissions::kReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"page".as_ptr(),
                kNullAddress_.p(),
                &raw const page,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda::call(
                        &raw const has_name,
                        page,
                        kName,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        309,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(page, kName)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_27.live()
                        }),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        // Free the page and check that the address range still has the correct name.
        let this_28 = subspace.op_arrow();
        ((**(this_28 as *const *const VirtualAddressSpace_vtable)).FreePages)(this_28, page, page_size);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda::call(
                        &raw const has_name,
                        page,
                        kName,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        313,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(page, kName)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        // Reallocate the same page and check that it still has the correct name.
        let this_33 = subspace.op_arrow();
        let reallocated_page: usize = ((**(this_33 as *const *const VirtualAddressSpace_vtable)).AllocatePages)(
            this_33,
            page,
            page_size,
            page_size,
            page_permissions::kReadWrite,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"reallocated_page".as_ptr(),
                c"page".as_ptr(),
                &raw const reallocated_page,
                &raw const page,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda::call(
                        &raw const has_name,
                        reallocated_page,
                        kName,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        319,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"has_name(reallocated_page, kName)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const VirtualAddressSpaceTest_TestSubspaceNaming_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test uses SignalSafeMapsParser, which is only available on Linux.
    }
}

pub static VirtualAddressSpaceTest_TestSubspaceNaming_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_VirtualAddressSpaceTest_TestSubspaceNaming_Test_test_info_() {
    *VirtualAddressSpaceTest_TestSubspaceNaming_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_833c_a833c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"VirtualAddressSpaceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestSubspaceNaming".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                271,
            ),
            __Cr_unique_ptr_833c_a833c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<VirtualAddressSpaceTest_TestSubspaceNaming_Test>>(
                    TestFactoryImpl::<VirtualAddressSpaceTest_TestSubspaceNaming_Test>::internal_new_f2b96(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VirtualAddressSpaceTest_TestSubspaceNaming_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl VirtualAddressSpaceTest_TestSubspaceNaming_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, addr: usize, expected_name: *const basic_string<i8>) -> bool {
        rt::local!(parser, SignalSafeMapsParser);
        SignalSafeMapsParser::ctor(parser, -1, true);
        let _parser = rt::guard(parser);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignalSafeMapsParser::IsValid(parser)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/virtual-address-space-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parser.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        loop {
            let mut entry = SignalSafeMapsParser::Next(parser);
            if !__Cr_optional_15d95::<MemoryRegion>::__Cr_to_bool_const_58295(&raw const entry) {
                break;
            }
            if addr >= (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).start
                && addr < (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).end
            {
                return !strstr_i8_ptr_i8_ptr_f5909(
                    &raw mut (*__Cr_optional_15d95::<MemoryRegion>::__Cr_op_arrow_757ff(&raw mut entry)).pathname
                        as *mut i8,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(expected_name),
                )
                .is_null();
            }
        }
        false
    }
}
