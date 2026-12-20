// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{
    asm_mov_05cd3ef5, asm_mov_12975e80, asm_mov_2d9b15e6, asm_mov_5f955880, asm_mov_d9bd898f, asm_mov_mov_mov_09ad0832,
    asm_mov_mov_mov_35af0126, asm_mov_mov_mov_4f470f1a, asm_mov_mov_mov_70ffdb17, asm_mov_mov_mov_ea938657,
};
use crate::lib::memory::{
    UniquePtrCheckStackAlignmentVisitor, UniquePtrGCStackTestIsOnStackForHeapValueTest,
    UniquePtrGCStackTestIsOnStackForStackValueTest, UniquePtrGCStackTestIteratePointersFindsCalleeSavedRegistersTest,
    UniquePtrGCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest,
    UniquePtrGCStackTestIteratePointersFindsOnStackValueTest,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting0Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting1Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting2Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting3Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting4Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting5Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting6Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting7Test,
    UniquePtrGCStackTestIteratePointersFindsParameterNesting8Test, UniquePtrGCStackTestStackAlignmentTest,
    UniquePtrI32, UniquePtrStack, UniquePtrStackScanner, UniquePtrStackScannerContainer, allocator, make_unique,
    make_unique_3,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform;
use crate::src::copies::lib::ostream::endl;
use crate::src::heap::base::stack::{Stack, StackVisitor};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_gc_stack_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTest {
    pub base: Test,
    pub stack: UniquePtrStack,
}

impl GCStackTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const GC_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrStack::destroy_2::<()>(&raw mut (*this).stack);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GC_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).stack = make_unique_3::<Stack>();
        Stack::set_stack_start(
            (*this).stack.arrow(),
            platform::Stack::get_stack_start().to_void_ptr(),
            /* check_for_tls= */ true,
        );
    }

    #[inline]
    pub unsafe fn get_stack(this: *const Self) -> *mut Stack { (*this).stack.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestVtable {
    pub destroy: unsafe fn(*mut GCStackTest),
    pub delete: unsafe fn(*mut GCStackTest),
    pub set_up: unsafe fn(*mut GCStackTest),
    pub tear_down: unsafe fn(*mut GCStackTest),
    pub test_body: unsafe fn(*mut GCStackTest),
    pub setup: unsafe fn(*mut GCStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_VTABLE: rt::Const<(rt::VTable<GCStackTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestVtable {
        destroy: GCStackTest::destroy,
        delete: |p0| unsafe {
            GCStackTest::destroy(p0);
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
pub struct GCStackTestIsOnStackForStackValueTest {
    pub base: GCStackTest,
}

impl GCStackTestIsOnStackForStackValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut dummy = std::ptr::null_mut::<rt::c_void>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Stack::is_on_stack(
                        &raw mut dummy as *const rt::c_void
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetStack()->IsOnStack(&dummy)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIsOnStackForStackValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsOnStackForStackValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrGCStackTestIsOnStackForStackValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIsOnStackForStackValueTest>>(TestFactoryImplVtable::<GCStackTestIsOnStackForStackValueTest>::new_gc_stack_test_is_on_stack_for_stack_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIsOnStackForStackValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_IS_ON_STACK_FOR_STACK_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForStackValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub delete: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest),
    pub setup: unsafe fn(*mut GCStackTestIsOnStackForStackValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_STACK_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIsOnStackForStackValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIsOnStackForStackValueTestVtable {
        destroy: GCStackTestIsOnStackForStackValueTest::destroy,
        delete: |p0| unsafe {
            GCStackTestIsOnStackForStackValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIsOnStackForStackValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForHeapValueTest {
    pub base: GCStackTest,
}

impl GCStackTestIsOnStackForHeapValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrI32, dummy = make_unique::<i32>(0));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Stack::is_on_stack(dummy.get() as *const rt::c_void)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        49,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"GetStack()->IsOnStack(dummy.get())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_is_on_stack_for_heap_value_test_test_info() {
    *GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIsOnStackForHeapValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsOnStackForHeapValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrGCStackTestIsOnStackForHeapValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIsOnStackForHeapValueTest>>(TestFactoryImplVtable::<GCStackTestIsOnStackForHeapValueTest>::new_gc_stack_test_is_on_stack_for_heap_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIsOnStackForHeapValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIsOnStackForHeapValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub delete: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest),
    pub setup: unsafe fn(*mut GCStackTestIsOnStackForHeapValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_IS_ON_STACK_FOR_HEAP_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIsOnStackForHeapValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIsOnStackForHeapValueTestVtable {
        destroy: GCStackTestIsOnStackForHeapValueTest::destroy,
        delete: |p0| unsafe {
            GCStackTestIsOnStackForHeapValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIsOnStackForHeapValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScanner {
    pub base: StackVisitor,
    pub container: UniquePtrStackScannerContainer,
    pub found: bool,
}

impl StackScanner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrStackScannerContainer::destroy_2::<()>(&raw mut (*this).container);
        StackVisitor::destroy(this as *mut StackVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScannerContainer {
    pub value: UniquePtrI32,
}

impl StackScannerContainer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrI32::destroy_3(&raw mut (*this).value); }
}

impl StackScanner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: StackVisitor::new(),
            container: UniquePtrStackScannerContainer::with_p(rt::new_at(
                rt::operator_new(size_of::<StackScannerContainer>()) as *mut StackScannerContainer,
                StackScannerContainer { value: UniquePtrI32::new() },
            )),
            found: false,
        };
        this.base.vptr = &raw const STACK_SCANNER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrI32::assign_move_unique_ptr_move_2(
            &raw mut (*this.container.arrow()).value,
            &mut rt::scoped(make_unique::<i32>(0)).0,
        );
        this
    }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        if address == (*(*this).container.arrow()).value.get() as *const rt::c_void {
            (*this).found = true;
        }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { (*this).found = false; }

    #[inline]
    pub unsafe fn found(this: *const Self) -> bool { (*this).found }

    #[inline]
    pub unsafe fn needle(this: *const Self) -> *mut i32 { (*(*this).container.arrow()).value.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackScannerVtable {
    pub destroy: unsafe fn(*mut StackScanner),
    pub delete: unsafe fn(*mut StackScanner),
    pub visit_pointer: unsafe fn(*mut StackScanner, *const rt::c_void),
}

pub static STACK_SCANNER_VTABLE: rt::Const<(rt::VTable<StackScannerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackScannerVtable {
        destroy: StackScanner::destroy,
        delete: |p0| unsafe {
            StackScanner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: StackScanner::visit_pointer,
    },
},));

impl Destroy<(), (), (), 0, 0, 0> for StackScannerContainer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackScannerContainer::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValueTest {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsOnStackValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: *mut i32 = std::ptr::null_mut::<i32>();
        rt::store_volatile(&raw mut tmp, StackScanner::needle(scanner.arrow()));
        Stack::iterate_pointers_for_testing(
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_on_stack_value_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsOnStackValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsOnStackValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrGCStackTestIteratePointersFindsOnStackValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsOnStackValueTest>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsOnStackValueTest>::new_gc_stack_test_iterate_pointers_finds_on_stack_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsOnStackValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValueTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest),
    pub setup: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsOnStackValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsOnStackValueTestVtable {
        destroy: GCStackTestIteratePointersFindsOnStackValueTest::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsOnStackValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsOnStackValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        // No check that the needle is initially not found as on some platforms it
        // may be part of  temporaries after setting it up through StackScanner.
        let mut tmp: *mut i32 = std::ptr::null_mut::<i32>();
        rt::store_volatile(&raw mut tmp, StackScanner::needle(scanner.arrow()));
        Stack::iterate_pointers_for_testing(
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_on_stack_value_potentially_unaligned_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsOnStackValuePotentiallyUnaligned".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                92,
            ),
            UniquePtrGCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest>::new_gc_stack_test_iterate_pointers_finds_on_stack_value_potentially_unaligned_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest),
    pub setup: unsafe fn(
        *mut GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_ON_STACK_VALUE_POTENTIALLY_UNALIGNED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTestVtable {
        destroy: GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsOnStackValuePotentiallyUnalignedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Prevent inlining as that would allow the compiler to prove that the parameter
/// must not actually be materialized.
///
/// Parameter positions are explicit to test various calling conventions.
#[inline(never)]
pub unsafe fn recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        return recursively_pass_on_parameter_impl(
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
        Stack::iterate_pointers_for_testing(stack, visitor);
        return p8;
    }
    std::ptr::null_mut::<rt::c_void>()
}

#[inline(never)]
pub unsafe fn recursively_pass_on_parameter(
    num: usize,
    parameter: *mut rt::c_void,
    stack: *mut Stack,
    visitor: *mut StackVisitor,
) -> *mut rt::c_void {
    match num {
        0 => {
            Stack::iterate_pointers_for_testing(stack, visitor);
            parameter
        }
        1 => recursively_pass_on_parameter_impl(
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
        2 => recursively_pass_on_parameter_impl(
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
        3 => recursively_pass_on_parameter_impl(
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
        4 => recursively_pass_on_parameter_impl(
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
        5 => recursively_pass_on_parameter_impl(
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
        6 => recursively_pass_on_parameter_impl(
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
        7 => recursively_pass_on_parameter_impl(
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
        8 => recursively_pass_on_parameter_impl(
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
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting0Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting0Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            0,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting0_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                200,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting0Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting0Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting0TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING0_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting0TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting0Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting1Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            1,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        213,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting1_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting1Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting1Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting1TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING1_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting1TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting1Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting2Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            2,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting2_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting2Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting2Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting2TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING2_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting2TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting2Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting3Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            3,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        229,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting3_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting3Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting3Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting3TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING3_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting3TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting3Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting4Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting4Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            4,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting4_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting4Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting4".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                232,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting4Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting4Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting4Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting4_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting4Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting4TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting4Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING4_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting4TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting4TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting4Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting4Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting4Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting5Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting5Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            5,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting5_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting5Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting5".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting5Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting5Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting5Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting5_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting5Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting5TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting5Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING5_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting5TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting5TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting5Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting5Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting5Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting6Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting6Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            6,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting6_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting6Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting6Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting6Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting6Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting6_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting6Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting6TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting6Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING6_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting6TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting6Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting6Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting6Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting7Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting7Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            7,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting7_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting7Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting7Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting7Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting7TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING7_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting7TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting7Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting8Test {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsParameterNesting8Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        let needle = recursively_pass_on_parameter(
            8,
            StackScanner::needle(scanner.arrow()) as *mut rt::c_void,
            GCStackTest::get_stack(this as *const GCStackTest),
            scanner.get() as *mut StackVisitor,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_void::<i32>(
                &raw mut gtest_ar,
                c"scanner->needle()".as_ptr(),
                c"needle".as_ptr(),
                &StackScanner::needle(scanner.arrow()),
                &raw const needle,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(scanner.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        271,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_parameter_nesting8_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsParameterNesting8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsParameterNesting8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrGCStackTestIteratePointersFindsParameterNesting8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsParameterNesting8Test>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsParameterNesting8Test>::new_gc_stack_test_iterate_pointers_finds_parameter_nesting8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestIteratePointersFindsParameterNesting8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Disabled on msvc, due to miscompilation, see https://crbug.com/v8/10658.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsParameterNesting8TestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsParameterNesting8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_PARAMETER_NESTING8_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsParameterNesting8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsParameterNesting8TestVtable {
        destroy: GCStackTestIteratePointersFindsParameterNesting8Test::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsParameterNesting8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsParameterNesting8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[inline(never)]
pub unsafe fn iterate_pointers_no_mangling(stack: *mut Stack, visitor: *mut StackVisitor) {
    Stack::iterate_pointers_for_testing(stack, visitor);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    pub base: GCStackTest,
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrStackScanner, scanner = make_unique::<StackScanner>(StackScanner::new()));
        asm_mov_5f955880();
        asm_mov_2d9b15e6();
        asm_mov_d9bd898f();
        asm_mov_12975e80();
        asm_mov_05cd3ef5();
        // Keep local raw pointers to keep instruction sequences small below.
        let local_stack = GCStackTest::get_stack(this as *const GCStackTest);
        let local_scanner = scanner.get();
        StackScanner::reset(local_scanner);
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5::call(
            &GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 { local_stack, local_scanner },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(local_scanner)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_fn(
                        Message::shl_i8_array::<4>(
                            Message::shl_i8_array::<55>(
                                t.live(),
                                rt::literal(b"pointer in callee-saved register not found. register: \0"),
                            ),
                            rt::literal(b"rbx\0"),
                        ),
                        Some(endl),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        StackScanner::reset(local_scanner);
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2::call(
            &GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 { local_stack, local_scanner },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(local_scanner)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_fn(
                        Message::shl_i8_array::<4>(
                            Message::shl_i8_array::<55>(
                                t.live(),
                                rt::literal(b"pointer in callee-saved register not found. register: \0"),
                            ),
                            rt::literal(b"r12\0"),
                        ),
                        Some(endl),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        StackScanner::reset(local_scanner);
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure::call(
            &GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure { local_stack, local_scanner },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(local_scanner)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_fn(
                        Message::shl_i8_array::<4>(
                            Message::shl_i8_array::<55>(
                                t.live(),
                                rt::literal(b"pointer in callee-saved register not found. register: \0"),
                            ),
                            rt::literal(b"r13\0"),
                        ),
                        Some(endl),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        StackScanner::reset(local_scanner);
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3::call(
            &GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 { local_stack, local_scanner },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(local_scanner)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_fn(
                        Message::shl_i8_array::<4>(
                            Message::shl_i8_array::<55>(
                                t.live(),
                                rt::literal(b"pointer in callee-saved register not found. register: \0"),
                            ),
                            rt::literal(b"r14\0"),
                        ),
                        Some(endl),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        StackScanner::reset(local_scanner);
        GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4::call(
            &GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 { local_stack, local_scanner },
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(StackScanner::found(local_scanner)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = Message::shl_fn(
                        Message::shl_i8_array::<4>(
                            Message::shl_i8_array::<55>(
                                t.live(),
                                rt::literal(b"pointer in callee-saved register not found. register: \0"),
                            ),
                            rt::literal(b"r15\0"),
                        ),
                        Some(endl),
                    ) as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"local_scanner->found()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_iterate_pointers_finds_callee_saved_registers_test_test_info() {
    *GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestIteratePointersFindsCalleeSavedRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratePointersFindsCalleeSavedRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrGCStackTestIteratePointersFindsCalleeSavedRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestIteratePointersFindsCalleeSavedRegistersTest>>(TestFactoryImplVtable::<GCStackTestIteratePointersFindsCalleeSavedRegistersTest>::new_gc_stack_test_iterate_pointers_finds_callee_saved_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 {
    pub local_stack: *mut Stack,
    pub local_scanner: *mut StackScanner,
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_ea938657(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(iterate_pointers_no_mangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_2 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_35af0126(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(iterate_pointers_no_mangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_3 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_09ad0832(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(iterate_pointers_no_mangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_4 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_70ffdb17(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(iterate_pointers_no_mangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTestTestBodyClosure_5 {
    #[inline(never)]
    pub unsafe fn call(this: *const Self) {
        asm_mov_mov_mov_4f470f1a(
            StackScanner::needle((*this).local_scanner) as *mut rt::c_void,
            (*this).local_stack as *mut rt::c_void,
            (*this).local_scanner as *mut rt::c_void,
            rt::stub(rt::fn_address(iterate_pointers_no_mangling as unsafe fn(*mut Stack, *mut StackVisitor)))
                as *mut rt::c_void,
        );
    }
}

impl GCStackTestIteratePointersFindsCalleeSavedRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr =
            &raw const GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub delete: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub set_up: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub tear_down: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub test_body: unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest),
    pub setup:
        unsafe fn(*mut GCStackTestIteratePointersFindsCalleeSavedRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_ITERATE_POINTERS_FINDS_CALLEE_SAVED_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCStackTestIteratePointersFindsCalleeSavedRegistersTestVtable {
        destroy: GCStackTestIteratePointersFindsCalleeSavedRegistersTest::destroy,
        delete: |p0| unsafe {
            GCStackTestIteratePointersFindsCalleeSavedRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCStackTestIteratePointersFindsCalleeSavedRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStackAlignmentVisitor {
    pub base: StackVisitor,
}

impl CheckStackAlignmentVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StackVisitor::new() };
        this.base.vptr = &raw const CHECK_STACK_ALIGNMENT_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StackVisitor::destroy(this as *mut StackVisitor); }

    #[inline]
    pub unsafe fn visit_pointer(this: *mut Self, p1: *const rt::c_void) {
        let mut f: [f32; 4] = [0.0f64 as f32, 0.0, 0.0, 0.0];
        let mut xmm: rt::x86::__m128 = rt::zeroed!(rt::x86::__m128);
        rt::store_volatile(&raw mut xmm, rt::x86::_mm_load_ps(&raw mut f as *const f32));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckStackAlignmentVisitorVtable {
    pub destroy: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub delete: unsafe fn(*mut CheckStackAlignmentVisitor),
    pub visit_pointer: unsafe fn(*mut CheckStackAlignmentVisitor, *const rt::c_void),
}

pub static CHECK_STACK_ALIGNMENT_VISITOR_VTABLE: rt::Const<(rt::VTable<CheckStackAlignmentVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CheckStackAlignmentVisitorVtable {
            destroy: CheckStackAlignmentVisitor::destroy,
            delete: |p0| unsafe {
                CheckStackAlignmentVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointer: CheckStackAlignmentVisitor::visit_pointer,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestStackAlignmentTest {
    pub base: GCStackTest,
}

impl GCStackTestStackAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrCheckStackAlignmentVisitor,
            checker = make_unique::<CheckStackAlignmentVisitor>(CheckStackAlignmentVisitor::new())
        );
        Stack::iterate_pointers_for_testing(
            GCStackTest::get_stack(this as *const GCStackTest),
            checker.get() as *mut StackVisitor,
        );
    }
}

pub static GC_STACK_TEST_STACK_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_stack_test_stack_alignment_test_test_info() {
    *GC_STACK_TEST_STACK_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCStackTestStackAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCStackTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_gc_stack_test(),
            SuiteApiResolver::<GCStackTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<GCStackTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/stack-unittest.cc".as_ptr(),
                470,
            ),
            UniquePtrGCStackTestStackAlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCStackTestStackAlignmentTest>>(
                    TestFactoryImplVtable::<GCStackTestStackAlignmentTest>::new_gc_stack_test_stack_alignment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCStackTestStackAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCStackTest::construct(this as *mut GCStackTest);
        (*this).base.base.vptr = &raw const GC_STACK_TEST_STACK_ALIGNMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GCStackTest::destroy(this as *mut GCStackTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCStackTestStackAlignmentTestVtable {
    pub destroy: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub delete: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub set_up: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub tear_down: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub test_body: unsafe fn(*mut GCStackTestStackAlignmentTest),
    pub setup: unsafe fn(*mut GCStackTestStackAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_STACK_TEST_STACK_ALIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<GCStackTestStackAlignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GCStackTestStackAlignmentTestVtable {
            destroy: GCStackTestStackAlignmentTest::destroy,
            delete: |p0| unsafe {
                GCStackTestStackAlignmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: GCStackTestStackAlignmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
