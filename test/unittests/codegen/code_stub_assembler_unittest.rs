// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-stub-assembler-unittest.cc, test/unittests/codegen/code-stub-assembler-unittest.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::memory::{
    UniquePtrCodeStubAssemblerTestArrayListAddEquivalentTest,
    UniquePtrCodeStubAssemblerTestArrayListAllocateEquivalentTest,
    UniquePtrCodeStubAssemblerTestArrayListElementsEquivalentTest, UniquePtrCodeStubAssemblerTestIntPtrMaxTest,
    UniquePtrCodeStubAssemblerTestIntPtrMinTest, UniquePtrCodeStubAssemblerTestShortCircuitLogicalOpsTest,
    UniquePtrCodeStubAssemblerTestSmiTagTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::VoidDescriptor;
use crate::src::codegen::tnode::{BoolT, TNode};
use crate::src::common::globals::{AllocationType, js_parameter_count};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::oddball_predicates::is_true;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::MaybeObject;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::node_test_utils::{is_bitcast_word_to_tagged_signed, is_int_ptr_constant};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_153_VALUE, SOURCE_LOCATION_IMPL_211_VALUE, SOURCE_LOCATION_IMPL_439_VALUE,
    SOURCE_LOCATION_IMPL_600_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_code_stub_assembler_test;
use crate::test_::unittests::test_utils::{TestWithContextAndZone, TestWithIsolate};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_eq_3, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTest {
    pub base: TestWithContextAndZone,
}

rt::derives!(CodeStubAssemblerTest, base: TestWithContextAndZone);

impl CodeStubAssemblerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContextAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_VTABLE: rt::Const<(rt::VTable<CodeStubAssemblerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CodeStubAssemblerTestVtable {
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
pub struct CodeStubAssemblerTestState {
    pub base: CodeAssemblerState,
}

rt::derives!(CodeStubAssemblerTestState, base: CodeAssemblerState);

impl CodeStubAssemblerTestState {
    #[inline]
    pub unsafe fn destroy(&self) { CodeAssemblerState::destroy(self); }
}

impl rt::Destroy for CodeStubAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerTestState) { CodeStubAssemblerTestState::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerForTest {
    pub base: CodeStubAssembler,
}

rt::derives!(CodeStubAssemblerForTest, base: CodeStubAssembler);

impl CodeStubAssemblerForTest {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeStubAssemblerTestState>) {
        CodeStubAssembler::construct(self, state.cast());
    }
}

impl rt::Destroy for CodeStubAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerForTest) { CodeStubAssemblerForTest::destroy(&*this) }
}

impl CodeStubAssemblerTestState {
    pub unsafe fn construct(&self, test: Ptr<CodeStubAssemblerTest>) {
        CodeAssemblerState::construct(
            self,
            TestWithIsolate::i_isolate(&*test),
            test.zone(),
            Ptr::to(&mut VoidDescriptor::new().base.base),
            CodeKind::FOR_TESTING,
            c"test".p(),
            builtin::NoBuiltinId,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestSmiTagTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestSmiTagTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestSmiTagTest {
    pub unsafe fn test_body(&self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(self.p().cast()));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let value = m.int_ptr_constant(44);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = is_int_ptr_constant(44 << (SMI_SHIFT_SIZE + SMI_TAG_SIZE)));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_bitcast_word_to_tagged_signed(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"m.SmiTag(value)".p(), Ptr::to(&mut m.smi_tag(value)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                        33,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = is_int_ptr_constant(44 >> (SMI_SHIFT_SIZE + SMI_TAG_SIZE)));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(
                gtest_ar.p(),
                c"m.SmiUntag(m.ReinterpretCast<Smi>(value))".p(),
                Ptr::to(&mut m.smi_untag(m.reinterpret_cast::<Smi>(value.to_node_ptr()))),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                    36,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmiTag".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    27,
                ))
                .0,
            ),
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                27,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                27,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestSmiTagTest>(
                    TestFactoryImpl::<CodeStubAssemblerTestSmiTagTest>::new_code_stub_assembler_test_smi_tag_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeStubAssemblerTestSmiTagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_SMI_TAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestSmiTagTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTestSmiTagTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_SMI_TAG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestSmiTagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestSmiTagTestVtable {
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
pub struct CodeStubAssemblerTestIntPtrMaxTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestIntPtrMaxTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestIntPtrMaxTest {
    pub unsafe fn test_body(&self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(self.p().cast()));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let a = m.int_ptr_constant(100);
        let b = m.int_ptr_constant(1);
        let z = m.int_ptr_max(a, b);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = is_int_ptr_constant(100));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"z".p(), z.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                    46,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_int_ptr_max_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntPtrMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 39)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 39), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 39), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestIntPtrMaxTest>(TestFactoryImpl::<CodeStubAssemblerTestIntPtrMaxTest>::new_code_stub_assembler_test_int_ptr_max_test())).0).release().cast())
    };
}

impl CodeStubAssemblerTestIntPtrMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestIntPtrMaxTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTestIntPtrMaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestIntPtrMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestIntPtrMaxTestVtable {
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
pub struct CodeStubAssemblerTestIntPtrMinTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestIntPtrMinTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestIntPtrMinTest {
    pub unsafe fn test_body(&self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(self.p().cast()));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let a = m.int_ptr_constant(100);
        let b = m.int_ptr_constant(1);
        let z = m.int_ptr_min(a, b);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = is_int_ptr_constant(1));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_2 = make_predicate_formatter_from_matcher(t)
            );
            t_2.call(gtest_ar.p(), c"z".p(), z.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                    57,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_int_ptr_min_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntPtrMin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 50), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestIntPtrMinTest>(TestFactoryImpl::<CodeStubAssemblerTestIntPtrMinTest>::new_code_stub_assembler_test_int_ptr_min_test())).0).release().cast())
    };
}

impl CodeStubAssemblerTestIntPtrMinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestIntPtrMinTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTestIntPtrMinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestIntPtrMinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestIntPtrMinTestVtable {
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

pub unsafe fn expect_array_lists_equal(array1: DirectHandle<ArrayList>, array2: DirectHandle<ArrayList>) {
    let array1_len = *Ptr::to(&mut array1.ulength()).value_move();
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_strong_alias::<HeapObjectSizeTag>(c"array1->capacity()".p(), c"array2->capacity()".p(), Ptr::to(&mut array1.capacity()), Ptr::to(&mut array2.capacity())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(),
                    68,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq_3!(
        array1_len.p(),
        Ptr::to(&mut array2.ulength()).value_move(),
        c"array1_len",
        c"array2->ulength().value()",
        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc",
        69
    );
    for i in 0..array1_len {
        expect_eq_2!(
            Ptr::to(&mut array1.get(i)),
            Ptr::to(&mut array2.get(i)),
            TaggedObject,
            TaggedObject,
            c"array1->get(i)",
            c"array2->get(i)",
            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc",
            71
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestArrayListAllocateEquivalentTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    pub unsafe fn test_body(&self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(
                tester = CodeAssemblerTester::construct_with_parameter_count(
                    TestWithIsolate::i_isolate(self),
                    js_parameter_count(0),
                    c"test".p()
                )
            );
            rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
            let array = assembler.allocate_array_list(assembler.uint32_constant(l));
            assembler.array_list_set(
                array,
                assembler.uint32_constant(0),
                TNode::from_t_node_undefined_read_only(assembler.undefined_constant()),
            );
            assembler.return_(TNode::from_t_node_array_list(array));
            <DirectHandle<Code>>::from_handle(tester.generate_code_close_and_escape())
        };
        let array1 = ArrayList::make_isolate(TestWithIsolate::i_isolate(self), l, AllocationType::Young);
        rt::local!(
            ft = FunctionTester::construct_with_code(TestWithIsolate::i_isolate(self), allocate_arraylist_in_csa, 0)
        );
        let array2 = ft.call_checked::<ArrayList, Handle_2<ArrayList>>();
        expect_array_lists_equal(array1, array2);
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_allocate_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayListAllocateEquivalent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 77), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestArrayListAllocateEquivalentTest>(TestFactoryImpl::<CodeStubAssemblerTestArrayListAllocateEquivalentTest>::new_code_stub_assembler_test_array_list_allocate_equivalent_test())).0).release().cast())
    };
}

impl CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListAllocateEquivalentTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest),
    pub setup:
        unsafe fn(*mut CodeStubAssemblerTestArrayListAllocateEquivalentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestArrayListAllocateEquivalentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestArrayListAllocateEquivalentTestVtable {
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
pub struct CodeStubAssemblerTestArrayListAddEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestArrayListAddEquivalentTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestArrayListAddEquivalentTest {
    pub unsafe fn test_body(&self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(
                tester = CodeAssemblerTester::construct_with_parameter_count(
                    TestWithIsolate::i_isolate(self),
                    js_parameter_count(0),
                    c"test".p()
                )
            );
            rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
            let mut array = assembler.allocate_array_list(assembler.uint32_constant(l));
            array = assembler.array_list_add(array, TNode::from_t_node_smi(assembler.smi_constant_i32(0)));
            array = assembler.array_list_add(array, TNode::from_t_node_smi(assembler.smi_constant_i32(1)));
            array = assembler.array_list_add(array, TNode::from_t_node_smi(assembler.smi_constant_i32(2)));
            array = assembler.array_list_add(array, TNode::from_t_node_smi(assembler.smi_constant_i32(3)));
            array = assembler.array_list_add(array, TNode::from_t_node_smi(assembler.smi_constant_i32(4)));
            assembler.return_(TNode::from_t_node_array_list(array));
            <DirectHandle<Code>>::from_handle(tester.generate_code_close_and_escape())
        };
        let mut array1 = ArrayList::make_isolate(TestWithIsolate::i_isolate(self), l, AllocationType::Young);
        for i in 0..5i32 {
            array1 = ArrayList::add(TestWithIsolate::i_isolate(self), array1, Smi::from_int(i), AllocationType::Young);
        }
        rt::local!(
            ft = FunctionTester::construct_with_code(TestWithIsolate::i_isolate(self), allocate_arraylist_in_csa, 0)
        );
        let list2 = ft.call_checked::<ArrayList, Handle_2<ArrayList>>();
        expect_array_lists_equal(array1, list2);
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_add_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayListAddEquivalent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 98)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 98), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 98), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestArrayListAddEquivalentTest>(TestFactoryImpl::<CodeStubAssemblerTestArrayListAddEquivalentTest>::new_code_stub_assembler_test_array_list_add_equivalent_test())).0).release().cast())
    };
}

impl CodeStubAssemblerTestArrayListAddEquivalentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListAddEquivalentTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTestArrayListAddEquivalentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestArrayListAddEquivalentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestArrayListAddEquivalentTestVtable {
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
pub struct CodeStubAssemblerTestArrayListElementsEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestArrayListElementsEquivalentTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestArrayListElementsEquivalentTest {
    pub unsafe fn test_body(&self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(
                tester = CodeAssemblerTester::construct_with_parameter_count(
                    TestWithIsolate::i_isolate(self),
                    js_parameter_count(0),
                    c"test".p()
                )
            );
            rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
            let mut list = assembler.allocate_array_list(assembler.uint32_constant(l));
            list = assembler.array_list_add(list, TNode::from_t_node_smi(assembler.smi_constant_i32(0)));
            list = assembler.array_list_add(list, TNode::from_t_node_smi(assembler.smi_constant_i32(1)));
            list = assembler.array_list_add(list, TNode::from_t_node_smi(assembler.smi_constant_i32(2)));
            list = assembler.array_list_add(list, TNode::from_t_node_smi(assembler.smi_constant_i32(3)));
            list = assembler.array_list_add(list, TNode::from_t_node_smi(assembler.smi_constant_i32(4)));
            assembler.return_(TNode::from_t_node_fixed_array(assembler.array_list_elements(list)));
            <DirectHandle<Code>>::from_handle(tester.generate_code_close_and_escape())
        };
        let mut array1 = ArrayList::make_isolate(TestWithIsolate::i_isolate(self), l, AllocationType::Young);
        for i in 0..5i32 {
            array1 = ArrayList::add(TestWithIsolate::i_isolate(self), array1, Smi::from_int(i), AllocationType::Young);
        }
        let elements1 = ArrayList::to_fixed_array(TestWithIsolate::i_isolate(self), array1, AllocationType::Young);
        rt::local!(
            ft = FunctionTester::construct_with_code(TestWithIsolate::i_isolate(self), allocate_arraylist_in_csa, 0)
        );
        let elements2 = ft.call_checked::<FixedArray, Handle_2<FixedArray>>();
        let elements1_len = *Ptr::to(&mut elements1.length()).value_move();
        let elements2_len = *Ptr::to(&mut elements2.length()).value_move();
        expect_eq_3!(
            elements1_len.p(),
            elements2_len.p(),
            c"elements1_len",
            c"elements2_len",
            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc",
            155
        );
        for i in 0..elements1_len {
            expect_eq_2!(
                Ptr::to(&mut elements1.get(i)),
                Ptr::to(&mut elements2.get(i)),
                TaggedObject,
                TaggedObject,
                c"elements1->get(i)",
                c"elements2->get(i)",
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc",
                157
            );
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_elements_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArrayListElementsEquivalent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 126), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestArrayListElementsEquivalentTest>(TestFactoryImpl::<CodeStubAssemblerTestArrayListElementsEquivalentTest>::new_code_stub_assembler_test_array_list_elements_equivalent_test())).0).release().cast())
    };
}

impl CodeStubAssemblerTestArrayListElementsEquivalentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListElementsEquivalentTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest),
    pub setup:
        unsafe fn(*mut CodeStubAssemblerTestArrayListElementsEquivalentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestArrayListElementsEquivalentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestArrayListElementsEquivalentTestVtable {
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
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    pub base: CodeStubAssemblerTest,
}

rt::derives!(CodeStubAssemblerTestShortCircuitLogicalOpsTest, base: CodeStubAssemblerTest);

impl CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    pub unsafe fn test_body(&self) {
        let code: DirectHandle<Code> = {
            rt::object!(
                tester = CodeAssemblerTester::construct_with_parameter_count(
                    TestWithIsolate::i_isolate(self),
                    js_parameter_count(0),
                    c"test".p()
                )
            );
            rt::object!(assembler = CodeStubAssembler::construct(tester.state()));
            let mut weak_undef = TNode::<MaybeObject>::from_t_node_heap_object_weak(
                assembler.make_weak(TNode::from_t_node_undefined_read_only(assembler.undefined_constant())),
            );
            // Without short-circuiting, CAST(weak_undef) in the un-taken branches would
            // fail the CSA_DCHECK in CAST(MaybeObject).
            let and_false = assembler.logical_and_fn(
                assembler.is_strong(weak_undef),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!({
                        let weak_undef = weak_undef.p();
                        move || {
                            assembler.is_undefined(
                                Ptr::to(
                                    &mut (*assembler)
                                        .cast_t_node::<MaybeObject>(*weak_undef, Ptr::new(rt::EMPTY.as_ptr())),
                                )
                                .to_t_node::<Object>(),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_439_VALUE.p() }),
                            )
                        }
                    }))
                    .0,
                ),
            );
            let or_true = assembler.logical_or(
                assembler.is_weak_or_cleared(weak_undef),
                Ptr::to(
                    &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!({
                        let weak_undef = weak_undef.p();
                        move || {
                            assembler.is_undefined(
                                Ptr::to(
                                    &mut (*assembler)
                                        .cast_t_node::<MaybeObject>(*weak_undef, Ptr::new(rt::EMPTY.as_ptr())),
                                )
                                .to_t_node::<Object>(),
                                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_211_VALUE.p() }),
                            )
                        }
                    }))
                    .0,
                ),
            );
            let any_true = assembler.logical_any_test_body_closure(
                assembler.is_strong(weak_undef),
                Ptr::to(&mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
                    assembler,
                    weak_undef: weak_undef.p(),
                }),
                Ptr::to(&mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
                    assembler,
                    weak_undef: weak_undef.p(),
                }),
                Ptr::to(&mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
                    assembler,
                    weak_undef: weak_undef.p(),
                }),
            );
            let ok = assembler.logical_and(
                assembler.word32_binary_not(TNode::from_t_node(and_false)),
                assembler.logical_and(or_true, any_true),
            );
            assembler.return_(TNode::from_t_node_boolean(assembler.select_boolean_constant(ok)));
            <DirectHandle<Code>>::from_handle(tester.generate_code_close_and_escape())
        };
        rt::local!(ft = FunctionTester::construct_with_code(TestWithIsolate::i_isolate(self), code, 0));
        let result = ft.call_checked::<Oddball, Handle_2<Oddball>>();
        expect_true_2!(
            is_true(result.deref().base),
            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc",
            c"IsTrue(*result)",
            194
        );
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_short_circuit_logical_ops_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeStubAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShortCircuitLogicalOps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 161)).0), get_type_id_code_stub_assembler_test(), SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 161), SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".p(), 161), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeStubAssemblerTestShortCircuitLogicalOpsTest>(TestFactoryImpl::<CodeStubAssemblerTestShortCircuitLogicalOpsTest>::new_code_stub_assembler_test_short_circuit_logical_ops_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
    pub assembler: Ptr<CodeStubAssembler>,
    pub weak_undef: Ptr<TNode<MaybeObject>>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> {
        self.assembler.logical_and_fn(
            self.assembler.is_strong(*self.weak_undef),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!(move || self.assembler.is_undefined(
                    Ptr::to(
                        &mut (*self.assembler)
                            .cast_t_node::<MaybeObject>(*self.weak_undef, Ptr::new(rt::EMPTY.as_ptr()))
                    )
                    .to_t_node::<Object>(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p() })
                )))
                .0,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
    pub assembler: Ptr<CodeStubAssembler>,
    pub weak_undef: Ptr<TNode<MaybeObject>>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> { self.assembler.is_weak_or_cleared(*self.weak_undef) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
    pub assembler: Ptr<CodeStubAssembler>,
    pub weak_undef: Ptr<TNode<MaybeObject>>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<BoolT> {
        self.assembler.is_undefined(
            Ptr::to(&mut (*self.assembler).cast_t_node::<MaybeObject>(*self.weak_undef, Ptr::new(rt::EMPTY.as_ptr())))
                .to_t_node::<Object>(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_600_VALUE.p() }),
        )
    }
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeStubAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestVtable {
    pub destroy: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest),
    pub delete: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest),
    pub set_up: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest),
    pub tear_down: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest),
    pub test_body: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest),
    pub setup: unsafe fn(*mut CodeStubAssemblerTestShortCircuitLogicalOpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeStubAssemblerTestShortCircuitLogicalOpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeStubAssemblerTestShortCircuitLogicalOpsTestVtable {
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
