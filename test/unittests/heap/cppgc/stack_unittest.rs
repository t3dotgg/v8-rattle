// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-unittest.cc

use crate::imports::{
    asm_mov_05cd3ef5, asm_mov_12975e80, asm_mov_2d9b15e6, asm_mov_5f955880, asm_mov_d9bd898f, asm_mov_mov_mov_09ad0832,
    asm_mov_mov_mov_35af0126, asm_mov_mov_mov_4f470f1a, asm_mov_mov_mov_70ffdb17, asm_mov_mov_mov_ea938657,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4df1_04df1, make_unique_T_712, unique_ptr_090e, unique_ptr_1c1f, unique_ptr_1f1f, unique_ptr_326c,
    unique_ptr_3671, unique_ptr_3f84, unique_ptr_457e, unique_ptr_6583, unique_ptr_7a74, unique_ptr_Container,
    unique_ptr_Stack, unique_ptr_c403, unique_ptr_cd84, unique_ptr_e36e, unique_ptr_f988, unique_ptr_fcfd,
    unique_ptr_i32,
};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Stack_0;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GCStackTest;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest {
    pub base: Test,
    pub stack_: unique_ptr_Stack,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_vtable {
    pub destroy: unsafe fn(*mut GCStackTest),
    pub delete: unsafe fn(*mut GCStackTest),
    pub SetUp: unsafe fn(*mut GCStackTest),
    pub TearDown: unsafe fn(*mut GCStackTest),
    pub TestBody: unsafe fn(*mut GCStackTest),
    pub Setup: unsafe fn(*mut GCStackTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_VTABLE: rt::Const<(rt::VTable<GCStackTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_vtable {
        destroy: GCStackTest::dtor,
        delete: |p0| unsafe {
            GCStackTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GCStackTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_Stack::__Cr_dtor_8d5dc(&raw mut (*this).stack_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GCStackTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack_ = make_unique_Stack_0();
        Stack::SetStackStart(
            (*this).stack_.op_arrow(),
            crate::src::base::platform::platform::Stack::GetStackStart().to_void_ptr(),
            /* check_for_tls= */ true,
        );
    }

    #[inline]
    pub unsafe fn GetStack(this: *const Self) -> *mut Stack { (*this).stack_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IsOnStackForStackValue_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IsOnStackForStackValue_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test),
    pub delete: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test),
    pub Setup: unsafe fn(*mut GCStackTest_IsOnStackForStackValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IsOnStackForStackValue_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IsOnStackForStackValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IsOnStackForStackValue_Test_vtable {
        destroy: GCStackTest_IsOnStackForStackValue_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IsOnStackForStackValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IsOnStackForStackValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IsOnStackForStackValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IsOnStackForStackValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut dummy = std::ptr::null_mut::<rt::c_void>();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Stack::IsOnStack(&raw mut dummy as *const rt::c_void)),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetStack()->IsOnStack(&dummy)".as_ptr(),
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

pub static GCStackTest_IsOnStackForStackValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IsOnStackForStackValue_Test_test_info_() {
    *GCStackTest_IsOnStackForStackValue_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_457e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsOnStackForStackValue".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        41,
                    );
                    t_2.live()
                },
                GetTypeId_GCStackTest(),
                SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                    41,
                ),
                SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                    41,
                ),
                unique_ptr_457e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IsOnStackForStackValue_Test>>(
                        TestFactoryImpl::<GCStackTest_IsOnStackForStackValue_Test>::internal_new_7cdb2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCStackTest_IsOnStackForStackValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IsOnStackForHeapValue_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IsOnStackForHeapValue_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test),
    pub delete: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test),
    pub Setup: unsafe fn(*mut GCStackTest_IsOnStackForHeapValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IsOnStackForHeapValue_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IsOnStackForHeapValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IsOnStackForHeapValue_Test_vtable {
        destroy: GCStackTest_IsOnStackForHeapValue_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IsOnStackForHeapValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IsOnStackForHeapValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IsOnStackForHeapValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr = &raw const GCStackTest_IsOnStackForHeapValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut dummy = make_unique_T_712::<i32>(0);
        let _dummy = rt::guard(&raw mut dummy);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Stack::IsOnStack(dummy.get() as *const rt::c_void)),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        49,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetStack()->IsOnStack(dummy.get())".as_ptr(),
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
    }
}

pub static GCStackTest_IsOnStackForHeapValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IsOnStackForHeapValue_Test_test_info_() {
    *GCStackTest_IsOnStackForHeapValue_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_326c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsOnStackForHeapValue".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        47,
                    );
                    t_2.live()
                },
                GetTypeId_GCStackTest(),
                SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                    47,
                ),
                SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                    47,
                ),
                unique_ptr_326c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IsOnStackForHeapValue_Test>>(
                        TestFactoryImpl::<GCStackTest_IsOnStackForHeapValue_Test>::internal_new_45daf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCStackTest_IsOnStackForHeapValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScanner {
    pub base: StackVisitor,
    pub container_: unique_ptr_Container,
    pub found_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScanner_vtable {
    pub destroy: unsafe fn(*mut StackScanner),
    pub delete: unsafe fn(*mut StackScanner),
    pub VisitPointer: unsafe fn(*mut StackScanner, *const rt::c_void),
}

pub static StackScanner_VTABLE: rt::Const<(rt::VTable<StackScanner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackScanner_vtable {
        destroy: StackScanner::dtor,
        delete: |p0| unsafe {
            StackScanner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: StackScanner::VisitPointer,
    },
},));

impl StackScanner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Container::__Cr_dtor_ce677(&raw mut (*this).container_);
        StackVisitor::dtor(this as *mut StackVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScanner_Container {
    pub value: unique_ptr_i32,
}

impl StackScanner_Container {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i32::__Cr_dtor_e449d(&raw mut (*this).value); }
}

impl StackScanner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            container_: unique_ptr_Container::new_165(rt::new_at(
                rt::operator_new(size_of::<StackScanner_Container>()) as *mut StackScanner_Container,
                StackScanner_Container { value: unique_ptr_i32::new_157() },
            )),
            found_: false,
        };
        this.base.vptr = &raw const StackScanner_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_i32::__Cr_op_assign_T_93b4f(
            &raw mut (*this.container_.op_arrow()).value,
            &mut rt::scoped(make_unique_T_712::<i32>(0)).0,
        );
        this
    }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, address: *const rt::c_void) {
        if address == (*(*this).container_.op_arrow()).value.get() as *const rt::c_void {
            (*this).found_ = true;
        }
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).found_ = false; }

    #[inline]
    pub unsafe fn found(this: *const Self) -> bool { (*this).found_ }

    #[inline]
    pub unsafe fn needle(this: *const Self) -> *mut i32 { (*(*this).container_.op_arrow()).value.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsOnStackValue_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsOnStackValue_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test),
    pub Setup:
        unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsOnStackValue_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsOnStackValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsOnStackValue_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsOnStackValue_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsOnStackValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsOnStackValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsOnStackValue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsOnStackValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: *mut i32 = std::ptr::null_mut::<i32>();
        rt::store_volatile(&raw mut tmp, StackScanner::needle(scanner.op_arrow()));
        Stack::IteratePointersForTesting(
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsOnStackValue_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsOnStackValue_Test_test_info_() {
    *GCStackTest_IteratePointersFindsOnStackValue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e36e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsOnStackValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_e36e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsOnStackValue_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsOnStackValue_Test>::internal_new_c4a06(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsOnStackValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: *mut i32 = std::ptr::null_mut::<i32>();
        rt::store_volatile(&raw mut tmp, StackScanner::needle(scanner.op_arrow()));
        Stack::IteratePointersForTesting(
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_test_info_() {
    *GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsOnStackValuePotentiallyUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_3f84::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test>,
                >(TestFactoryImpl::<
                    GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test,
                >::internal_new_bad12());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsOnStackValuePotentiallyUnaligned_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

/// Prevent inlining as that would allow the compiler to prove that the parameter
/// must not actually be materialized.
///
/// Parameter positions are explicit to test various calling conventions.
#[inline(never)]
pub unsafe fn RecursivelyPassOnParameterImpl(
    p1: *mut rt::c_void,
    p2: *mut rt::c_void,
    p3: *mut rt::c_void,
    p4: *mut rt::c_void,
    p5: *mut rt::c_void,
    p6: *mut rt::c_void,
    p7: *mut rt::c_void,
    p8: *mut rt::c_void,
    stack: *mut Stack,
    visitor: *mut StackVisitor,
) -> *mut rt::c_void {
    if !p1.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            p1,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p2.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p2,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p3.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p3,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p4.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p4,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p5.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p5,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p6.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p6,
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        );
    } else if !p7.is_null() {
        return RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            p7,
            stack,
            visitor,
        );
    } else if !p8.is_null() {
        Stack::IteratePointersForTesting(stack, visitor);
        return p8;
    }
    std::ptr::null_mut::<rt::c_void>()
}

#[inline(never)]
pub unsafe fn RecursivelyPassOnParameter(
    num: usize,
    parameter: *mut rt::c_void,
    stack: *mut Stack,
    visitor: *mut StackVisitor,
) -> *mut rt::c_void {
    match num {
        0 => {
            Stack::IteratePointersForTesting(stack, visitor);
            parameter
        }
        1 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            stack,
            visitor,
        ),
        2 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        3 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        4 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        5 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        6 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        7 => RecursivelyPassOnParameterImpl(
            std::ptr::null_mut::<rt::c_void>(),
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        8 => RecursivelyPassOnParameterImpl(
            parameter,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
            stack,
            visitor,
        ),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting0_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting0_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting0_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting0_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting0_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting0_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting0_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting0_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting0_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting0_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting0_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            0,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting0_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting0_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4df1_04df1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    200,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                200,
            ),
            __Cr_unique_ptr_4df1_04df1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting0_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting0_Test>::internal_new_d1b8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting1_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting1_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting1_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting1_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting1_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting1_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting1_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting1_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting1_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting1_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            1,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting1_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_7a74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting1_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting1_Test>::internal_new_9818a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting2_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting2_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting2_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting2_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting2_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting2_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting2_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting2_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting2_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting2_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            2,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting2_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f988);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_f988::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting2_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting2_Test>::internal_new_f3ea9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting3_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting3_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting3_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting3_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting3_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting3_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting3_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting3_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting3_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting3_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting3_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            3,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting3_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting3_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                224,
            ),
            unique_ptr_1c1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting3_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting3_Test>::internal_new_b9946(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting4_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting4_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting4_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting4_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting4_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting4_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting4_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting4_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting4_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting4_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting4_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting4_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting4_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting4_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting4_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting4_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            4,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting4_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting4_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting4_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_090e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    232,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                232,
            ),
            unique_ptr_090e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting4_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting4_Test>::internal_new_76d10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting4_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting5_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting5_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting5_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting5_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting5_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting5_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting5_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting5_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting5_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting5_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting5_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting5_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting5_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting5_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting5_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting5_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            5,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting5_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting5_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting5_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fcfd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_fcfd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting5_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting5_Test>::internal_new_bd5b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting5_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting6_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting6_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting6_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting6_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting6_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting6_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting6_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting6_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting6_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting6_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting6_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            6,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting6_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting6_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f1f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_1f1f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting6_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting6_Test>::internal_new_5762f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting7_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting7_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting7_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting7_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting7_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting7_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting7_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting7_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting7_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting7_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            7,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting7_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting7_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd84);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_cd84::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting7_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting7_Test>::internal_new_2f4de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

// Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting8_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsParameterNesting8_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting8_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting8_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting8_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting8_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsParameterNesting8_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsParameterNesting8_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsParameterNesting8_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsParameterNesting8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsParameterNesting8_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsParameterNesting8_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsParameterNesting8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsParameterNesting8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsParameterNesting8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsParameterNesting8_Test_VTABLE.0.0.slots as *const rt::Table;
        // Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        let needle = RecursivelyPassOnParameter(
            8,
            StackScanner::needle(scanner.op_arrow()) as *mut rt::c_void,
            GCStackTest::GetStack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.op_arrow()),
                &raw const needle,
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
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(scanner.op_arrow())),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        271,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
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

pub static GCStackTest_IteratePointersFindsParameterNesting8_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsParameterNesting8_Test_test_info_() {
    *GCStackTest_IteratePointersFindsParameterNesting8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c403);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsParameterNesting8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                266,
            ),
            unique_ptr_c403::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_IteratePointersFindsParameterNesting8_Test>>(
                    TestFactoryImpl::<GCStackTest_IteratePointersFindsParameterNesting8_Test>::internal_new_c21c8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsParameterNesting8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[inline(never)]
pub unsafe fn IteratePointersNoMangling(stack: *mut Stack, visitor: *mut StackVisitor) {
    Stack::IteratePointersForTesting(stack, visitor);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test),
    pub delete: unsafe fn(*mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test),
    pub Setup: unsafe fn(
        *mut GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_vtable {
        destroy: GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test::dtor,
        delete: |p0| unsafe {
            GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut scanner = make_unique_T_712::<StackScanner>(StackScanner::new());
        let _scanner = rt::guard(&raw mut scanner);
        asm_mov_5f955880();
        asm_mov_2d9b15e6();
        asm_mov_d9bd898f();
        asm_mov_12975e80();
        asm_mov_05cd3ef5();
        // Keep local raw pointers to keep instruction sequences small below.
        let local_stack = GCStackTest::GetStack(this as *const GCStackTest);
        let local_scanner = scanner.get();
        StackScanner::Reset(local_scanner);
        internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_46b81::call(
            &internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_46b81 {
                local_stack,
                local_scanner,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(local_scanner)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = Message::op_shl(
                        Message::op_shl_i8_array_ref::<4>(
                            Message::op_shl_i8_array_ref::<55>(
                                t_1.live(),
                                c"pointer in callee-saved register not found. register: ".as_ptr() as *const [i8; 55],
                            ),
                            c"rbx".as_ptr() as *const [i8; 4],
                        ),
                        Some(endl_i8_char_traits_i8),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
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
        StackScanner::Reset(local_scanner);
        internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_09301::call(
            &internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_09301 {
                local_stack,
                local_scanner,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(local_scanner)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = Message::op_shl(
                        Message::op_shl_i8_array_ref::<4>(
                            Message::op_shl_i8_array_ref::<55>(
                                t_5.live(),
                                c"pointer in callee-saved register not found. register: ".as_ptr() as *const [i8; 55],
                            ),
                            c"r12".as_ptr() as *const [i8; 4],
                        ),
                        Some(endl_i8_char_traits_i8),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        StackScanner::Reset(local_scanner);
        internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_fa2c3::call(
            &internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_fa2c3 {
                local_stack,
                local_scanner,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(local_scanner)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = Message::op_shl(
                        Message::op_shl_i8_array_ref::<4>(
                            Message::op_shl_i8_array_ref::<55>(
                                t_9.live(),
                                c"pointer in callee-saved register not found. register: ".as_ptr() as *const [i8; 55],
                            ),
                            c"r13".as_ptr() as *const [i8; 4],
                        ),
                        Some(endl_i8_char_traits_i8),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        StackScanner::Reset(local_scanner);
        internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_8958f::call(
            &internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_8958f {
                local_stack,
                local_scanner,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(local_scanner)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = Message::op_shl(
                        Message::op_shl_i8_array_ref::<4>(
                            Message::op_shl_i8_array_ref::<55>(
                                t_13.live(),
                                c"pointer in callee-saved register not found. register: ".as_ptr() as *const [i8; 55],
                            ),
                            c"r14".as_ptr() as *const [i8; 4],
                        ),
                        Some(endl_i8_char_traits_i8),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        StackScanner::Reset(local_scanner);
        internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_ff9e7::call(
            &internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_ff9e7 {
                local_stack,
                local_scanner,
            },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackScanner::found(local_scanner)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = Message::op_shl(
                        Message::op_shl_i8_array_ref::<4>(
                            Message::op_shl_i8_array_ref::<55>(
                                t_17.live(),
                                c"pointer in callee-saved register not found. register: ".as_ptr() as *const [i8; 55],
                            ),
                            c"r15".as_ptr() as *const [i8; 4],
                        ),
                        Some(endl_i8_char_traits_i8),
                    ) as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_test_info_() {
    *GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6583);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratePointersFindsCalleeSavedRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_6583::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test>,
                >(TestFactoryImpl::<
                    GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test,
                >::internal_new_42ccf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_fa2c3 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_09301 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_8958f {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_ff9e7 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_46b81 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

impl internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_fa2c3 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_ea938657(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(IteratePointersNoMangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_09301 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_35af0126(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(IteratePointersNoMangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_8958f {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_09ad0832(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(IteratePointersNoMangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_ff9e7 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_70ffdb17(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(IteratePointersNoMangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl internal_GCStackTest_IteratePointersFindsCalleeSavedRegisters_Test_TestBody_Lambda_377_46b81 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_4f470f1a(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(IteratePointersNoMangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStackAlignmentVisitor {
    pub base: StackVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStackAlignmentVisitor_vtable {
    pub destroy: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub delete: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub VisitPointer: unsafe fn(*mut CheckStackAlignmentVisitor, *const rt::c_void),
}

pub static CheckStackAlignmentVisitor_VTABLE: rt::Const<(rt::VTable<CheckStackAlignmentVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckStackAlignmentVisitor_vtable {
            destroy: CheckStackAlignmentVisitor::dtor,
            delete: |p0| unsafe {
                CheckStackAlignmentVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointer: CheckStackAlignmentVisitor::VisitPointer,
        },
    },));

impl CheckStackAlignmentVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StackVisitor::new() };
        this.base.vptr = &raw const CheckStackAlignmentVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackVisitor::dtor(this as *mut StackVisitor); }

    #[inline]
    pub unsafe fn VisitPointer(this: *mut Self, p1: *const rt::c_void) {
        let mut f: [f32; 4] = [0.0f64 as f32, 0.0, 0.0, 0.0];
        let mut xmm: rt::x86::__m128 = rt::zeroed!(rt::x86::__m128);
        rt::store_volatile(&raw mut xmm, rt::x86::_mm_load_ps(&raw mut f as *const f32));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_StackAlignment_Test {
    pub base: GCStackTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest_StackAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut GCStackTest_StackAlignment_Test),
    pub delete: unsafe fn(*mut GCStackTest_StackAlignment_Test),
    pub SetUp: unsafe fn(*mut GCStackTest_StackAlignment_Test),
    pub TearDown: unsafe fn(*mut GCStackTest_StackAlignment_Test),
    pub TestBody: unsafe fn(*mut GCStackTest_StackAlignment_Test),
    pub Setup: unsafe fn(*mut GCStackTest_StackAlignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCStackTest_StackAlignment_Test_VTABLE: rt::Const<(rt::VTable<GCStackTest_StackAlignment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCStackTest_StackAlignment_Test_vtable {
            destroy: GCStackTest_StackAlignment_Test::dtor,
            delete: |p0| unsafe {
                GCStackTest_StackAlignment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GCStackTest_StackAlignment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GCStackTest_StackAlignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GCStackTest::ctor(this as *mut GCStackTest);
        (*this).base.base.vptr = &raw const GCStackTest_StackAlignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut checker = make_unique_T_712::<CheckStackAlignmentVisitor>(CheckStackAlignmentVisitor::new());
        let _checker = rt::guard(&raw mut checker);
        Stack::IteratePointersForTesting(
            GCStackTest::GetStack(this as *const GCStackTest),
            checker.get() as *mut StackVisitor,
        );
    }
}

pub static GCStackTest_StackAlignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCStackTest_StackAlignment_Test_test_info_() {
    *GCStackTest_StackAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3671);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            GetTypeId_GCStackTest(),
            SuiteApiResolver::<GCStackTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<GCStackTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                470,
            ),
            unique_ptr_3671::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCStackTest_StackAlignment_Test>>(TestFactoryImpl::<
                    GCStackTest_StackAlignment_Test,
                >::internal_new_aeaa8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTest_StackAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GCStackTest::dtor(this as *mut GCStackTest); }
}
