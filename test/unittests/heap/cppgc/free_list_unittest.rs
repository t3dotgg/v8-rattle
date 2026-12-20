// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/free-list-unittest.cc

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1a05, unique_ptr_3a70, unique_ptr_5417, unique_ptr_65c6, unique_ptr_7dec,
    unique_ptr_8789, unique_ptr_e428, unique_ptr_f33c,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::__Cr_vector_Block_04348;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::iterator::base_Reversed_T_104_3096f;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::kPageSizeLog2;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::lib::__numeric::accumulate::accumulate_12ac;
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
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub address_: *mut rt::c_void,
    pub size_: usize,
}

impl Block {
    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { address_: rt::calloc(1usize, size), size_: size } }

    #[inline]
    pub unsafe fn new_Block_ref(other: *mut Self) -> Self {
        let this = Self { address_: (*other).address_, size_: (*other).size_ };
        (*other).address_ = std::ptr::null_mut::<rt::c_void>();
        (*other).size_ = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::free((*this).address_); }

    #[inline]
    pub unsafe fn Address(this: *const Self) -> *mut rt::c_void { (*this).address_ }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { (*this).size_ }
}

pub unsafe fn CreateEntries(ret: *mut __Cr_vector_Block_04348) {
    *ret = __Cr_vector_Block_04348::new();
    let _vector = rt::guard(ret);
    __Cr_vector_Block_04348::__Cr_reserve_usize_e94e0(ret, kPageSizeLog2);
    for i in CreateEntries_kFreeListEntrySizeLog2..kPageSizeLog2 {
        __Cr_vector_Block_04348::emplace_back_usize(ret, &mut 1usize.wrapping_shl(i as u32));
    }
    core::mem::forget(_vector);
}

pub const CreateEntries_kFreeListEntrySizeLog2: usize = 4;

pub unsafe fn CreatePopulatedFreeList(ret: *mut FreeList, blocks: *const __Cr_vector_Block_04348) {
    FreeList::ctor(ret);
    for block in
        rt::each(__Cr_vector_Block_04348::begin_const(blocks).__i_, __Cr_vector_Block_04348::end_const(blocks).__i_)
    {
        FreeList::Add(ret, FreeList_Block { address: Block::Address(block), size: Block::Size(block) });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Empty_Test),
    pub delete: unsafe fn(*mut FreeListTest_Empty_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Empty_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Empty_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Empty_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Empty_Test_vtable {
            destroy: FreeListTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(list, FreeList);
        FreeList::ctor(list);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list)),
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
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::Size(list),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let block = FreeList::Allocate(list, 16);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"block.address".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                block.address,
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"block.size".as_ptr(),
                &0,
                &raw const block.size,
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static FreeListTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Empty_Test_test_info_() {
    *FreeListTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_65c6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Empty_Test>>(TestFactoryImpl::<
                    FreeListTest_Empty_Test,
                >::internal_new_9ed8e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Add_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Add_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Add_Test),
    pub delete: unsafe fn(*mut FreeListTest_Add_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Add_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Add_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Add_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Add_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Add_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Add_Test_vtable {
            destroy: FreeListTest_Add_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Add_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Add_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(blocks, __Cr_vector_Block_04348);
        CreateEntries(blocks);
        let _blocks = rt::guard(blocks);
        rt::local!(list, FreeList);
        CreatePopulatedFreeList(list, blocks);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list)),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let allocated_size = accumulate_12ac(
            __Cr_vector_Block_04348::cbegin(blocks),
            __Cr_vector_Block_04348::cend(blocks),
            0,
            FreeListTest_Add_Test_TestBody_Lambda { _empty: 0 },
        ) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"allocated_size".as_ptr(),
                c"list.Size()".as_ptr(),
                &raw const allocated_size,
                &FreeList::Size(list),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static FreeListTest_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Add_Test_test_info_() {
    *FreeListTest_Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_3a70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Add_Test>>(TestFactoryImpl::<
                    FreeListTest_Add_Test,
                >::internal_new_bbc2e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Add_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl FreeListTest_Add_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, acc: usize, b: *const Block) -> usize { acc.wrapping_add(Block::Size(b)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_AddWasted_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_AddWasted_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_AddWasted_Test),
    pub delete: unsafe fn(*mut FreeListTest_AddWasted_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_AddWasted_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_AddWasted_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_AddWasted_Test),
    pub Setup: unsafe fn(*mut FreeListTest_AddWasted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_AddWasted_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_AddWasted_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_AddWasted_Test_vtable {
            destroy: FreeListTest_AddWasted_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_AddWasted_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_AddWasted_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_AddWasted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_AddWasted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(list, FreeList);
        FreeList::ctor(list);
        rt::local!(buffer, rt::Align4<[u8; 8]>);
        FreeList::Add(
            list,
            FreeList_Block {
                address: &raw mut (*buffer).0 as *mut rt::c_void,
                size: size_of::<[u8; size_of::<HeapObjectHeader>()]>(),
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::Size(list),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list)),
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
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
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
    }
}

pub static FreeListTest_AddWasted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_AddWasted_Test_test_info_() {
    *FreeListTest_AddWasted_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8789);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddWasted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_8789::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_AddWasted_Test>>(TestFactoryImpl::<
                    FreeListTest_AddWasted_Test,
                >::internal_new_1c6db(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_AddWasted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Clear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Clear_Test),
    pub delete: unsafe fn(*mut FreeListTest_Clear_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Clear_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Clear_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Clear_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Clear_Test_vtable {
            destroy: FreeListTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(blocks, __Cr_vector_Block_04348);
        CreateEntries(blocks);
        let _blocks = rt::guard(blocks);
        rt::local!(list, FreeList);
        CreatePopulatedFreeList(list, blocks);
        FreeList::Clear(list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::Size(list),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list)),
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
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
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
    }
}

pub static FreeListTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Clear_Test_test_info_() {
    *FreeListTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7dec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_7dec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Clear_Test>>(TestFactoryImpl::<
                    FreeListTest_Clear_Test,
                >::internal_new_0247c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Move_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Move_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Move_Test),
    pub delete: unsafe fn(*mut FreeListTest_Move_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Move_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Move_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Move_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Move_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Move_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Move_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Move_Test_vtable {
            destroy: FreeListTest_Move_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Move_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Move_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Move_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Move_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(blocks, __Cr_vector_Block_04348);
            CreateEntries(blocks);
            let _blocks = rt::guard(blocks);
            rt::local!(list1, FreeList);
            CreatePopulatedFreeList(list1, blocks);
            let expected_size = FreeList::Size(list1);
            rt::local!(list2, FreeList);
            FreeList::ctor_FreeList_ref(list2, list1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"list2.Size()".as_ptr(),
                    &raw const expected_size,
                    &FreeList::Size(list2),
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
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            113,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list2)),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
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
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"list1.Size()".as_ptr(),
                    &0,
                    &FreeList::Size(list1),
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
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list1)),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            116,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list1.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
        {
            rt::local!(blocks1, __Cr_vector_Block_04348);
            CreateEntries(blocks1);
            let _blocks1 = rt::guard(blocks1);
            rt::local!(list1, FreeList);
            CreatePopulatedFreeList(list1, blocks1);
            let expected_size = FreeList::Size(list1);
            rt::local!(blocks2, __Cr_vector_Block_04348);
            CreateEntries(blocks2);
            let _blocks2 = rt::guard(blocks2);
            rt::local!(list2, FreeList);
            CreatePopulatedFreeList(list2, blocks2);
            FreeList::op_assign(list2, list1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"expected_size".as_ptr(),
                    c"list2.Size()".as_ptr(),
                    &raw const expected_size,
                    &FreeList::Size(list2),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            127,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list2)),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            128,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"list1.Size()".as_ptr(),
                    &0,
                    &FreeList::Size(list1),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            129,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list1)),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            130,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_28.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list1.IsEmpty()".as_ptr(),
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
        }
    }
}

pub static FreeListTest_Move_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Move_Test_test_info_() {
    *FreeListTest_Move_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e428);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_e428::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Move_Test>>(TestFactoryImpl::<
                    FreeListTest_Move_Test,
                >::internal_new_45674(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Move_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Append_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Append_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Append_Test),
    pub delete: unsafe fn(*mut FreeListTest_Append_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Append_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Append_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Append_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Append_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Append_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Append_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Append_Test_vtable {
            destroy: FreeListTest_Append_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Append_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Append_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Append_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Append_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(blocks1, __Cr_vector_Block_04348);
        CreateEntries(blocks1);
        let _blocks1 = rt::guard(blocks1);
        rt::local!(list1, FreeList);
        CreatePopulatedFreeList(list1, blocks1);
        let list1_size = FreeList::Size(list1);
        rt::local!(blocks2, __Cr_vector_Block_04348);
        CreateEntries(blocks2);
        let _blocks2 = rt::guard(blocks2);
        rt::local!(list2, FreeList);
        CreatePopulatedFreeList(list2, blocks2);
        let list2_size = FreeList::Size(list1);
        FreeList::Append(list2, list1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"list1_size + list2_size".as_ptr(),
                c"list2.Size()".as_ptr(),
                &list1_size.wrapping_add(list2_size),
                &FreeList::Size(list2),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list2)),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        145,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list1.Size()".as_ptr(),
                &0,
                &FreeList::Size(list1),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        147,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list1.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static FreeListTest_Append_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Append_Test_test_info_() {
    *FreeListTest_Append_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5417);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Append".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                134,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                134,
            ),
            unique_ptr_5417::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Append_Test>>(TestFactoryImpl::<
                    FreeListTest_Append_Test,
                >::internal_new_0588e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Append_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Contains_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Contains_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Contains_Test),
    pub delete: unsafe fn(*mut FreeListTest_Contains_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Contains_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Contains_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Contains_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Contains_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Contains_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Contains_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Contains_Test_vtable {
            destroy: FreeListTest_Contains_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Contains_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Contains_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Contains_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Contains_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(blocks, __Cr_vector_Block_04348);
        CreateEntries(blocks);
        let _blocks = rt::guard(blocks);
        rt::local!(list, FreeList);
        CreatePopulatedFreeList(list, blocks);
        for block in rt::each(__Cr_vector_Block_04348::begin(blocks).__i_, __Cr_vector_Block_04348::end(blocks).__i_) {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(FreeList::ContainsForTesting(
                        list,
                        FreeList_Block { address: Block::Address(block), size: Block::Size(block) },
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
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                                __size_: 53,
                                _of: std::marker::PhantomData,
                            },
                            164,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"list.ContainsForTesting({block.Address(), block.Size()})".as_ptr(),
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
        }
    }
}

pub static FreeListTest_Contains_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Contains_Test_test_info_() {
    *FreeListTest_Contains_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f33c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_f33c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Contains_Test>>(TestFactoryImpl::<
                    FreeListTest_Contains_Test,
                >::internal_new_ce9eb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Contains_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Allocate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListTest_Allocate_Test_vtable {
    pub destroy: unsafe fn(*mut FreeListTest_Allocate_Test),
    pub delete: unsafe fn(*mut FreeListTest_Allocate_Test),
    pub SetUp: unsafe fn(*mut FreeListTest_Allocate_Test),
    pub TearDown: unsafe fn(*mut FreeListTest_Allocate_Test),
    pub TestBody: unsafe fn(*mut FreeListTest_Allocate_Test),
    pub Setup: unsafe fn(*mut FreeListTest_Allocate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FreeListTest_Allocate_Test_VTABLE: rt::Const<(rt::VTable<FreeListTest_Allocate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FreeListTest_Allocate_Test_vtable {
            destroy: FreeListTest_Allocate_Test::dtor,
            delete: |p0| unsafe {
                FreeListTest_Allocate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FreeListTest_Allocate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FreeListTest_Allocate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FreeListTest_Allocate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut blocks = __Cr_vector_Block_04348::new();
        let _blocks = rt::guard(&raw mut blocks);
        __Cr_vector_Block_04348::__Cr_reserve_usize_e94e0(&raw mut blocks, kPageSizeLog2);
        for i in FreeListTest_Allocate_Test_TestBody_kFreeListEntrySizeLog2..kPageSizeLog2 {
            __Cr_vector_Block_04348::emplace_back_usize(&raw mut blocks, &mut 1usize.wrapping_shl(i as u32));
        }
        rt::local!(list, FreeList);
        CreatePopulatedFreeList(list, &raw const blocks);
        // Try allocate from the biggest block.
        let range_1 = base_Reversed_T_104_3096f::<Block>(&raw mut blocks);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_5f9c1::<Block>(begin_1, end_1) {
            let block = begin_1.__Cr_op_deref_const_390b9() as *const Block;
            let result = FreeList::Allocate(list, Block::Size(block));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_void_ptr_void_ptr(
                    &raw mut gtest_ar,
                    c"block.Address()".as_ptr(),
                    c"result.address".as_ptr(),
                    &Block::Address(block),
                    &raw const result.address,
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
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            183,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"block.Size()".as_ptr(),
                    c"result.size".as_ptr(),
                    &Block::Size(block),
                    &raw const result.size,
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
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            184,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            reverse_iterator::<__wrap_iter<*mut Block>>::__Cr_op_inc_993af(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"list.Size()".as_ptr(),
                &0,
                &FreeList::Size(list),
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(FreeList::IsEmpty(list)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Check that allocation fails for empty list:
        let empty_block = FreeList::Allocate(list, 8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"empty_block.address".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                empty_block.address,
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"empty_block.size".as_ptr(),
                &0,
                &raw const empty_block.size,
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
                        c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static FreeListTest_Allocate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FreeListTest_Allocate_Test_test_info_() {
    *FreeListTest_Allocate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1a05);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FreeListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/free-list-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_1a05::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FreeListTest_Allocate_Test>>(TestFactoryImpl::<
                    FreeListTest_Allocate_Test,
                >::internal_new_00c6b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FreeListTest_Allocate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const FreeListTest_Allocate_Test_TestBody_kFreeListEntrySizeLog2: usize = 4;
