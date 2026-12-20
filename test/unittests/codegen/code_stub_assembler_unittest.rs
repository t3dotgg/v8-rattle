// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-stub-assembler-unittest.cc, test/unittests/codegen/code-stub-assembler-unittest.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::memory::{
    UniquePtrCodeStubAssemblerTestArrayListAddEquivalentTest,
    UniquePtrCodeStubAssemblerTestArrayListAllocateEquivalentTest,
    UniquePtrCodeStubAssemblerTestArrayListElementsEquivalentTest, UniquePtrCodeStubAssemblerTestIntPtrMaxTest,
    UniquePtrCodeStubAssemblerTestIntPtrMinTest, UniquePtrCodeStubAssemblerTestShortCircuitLogicalOpsTest,
    UniquePtrCodeStubAssemblerTestSmiTagTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::VoidDescriptor;
use crate::src::codegen::tnode::{BoolT, IntPtrT, TNode, Word32T};
use crate::src::common::globals::{AllocationType, js_parameter_count};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerState};
use crate::src::compiler::node::Node;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase, TaggedArrayBaseArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::oddball_predicates::is_true;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::UnionHeapObject;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::compiler::node_test_utils::{is_bitcast_word_to_tagged_signed, is_int_ptr_constant};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_150_VALUE, SOURCE_LOCATION_IMPL_309_VALUE, SOURCE_LOCATION_IMPL_472_VALUE,
    SOURCE_LOCATION_IMPL_512_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_code_stub_assembler_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithContext,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherIntPtrT, MatcherCastImplNodePtrMatcherSmi, PredicateFormatterFromMatcher,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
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
pub struct CodeStubAssemblerTest {
    pub base: WithZoneMixinTestWithContext,
}

impl CodeStubAssemblerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithContext::construct(this as *mut WithZoneMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const CODE_STUB_ASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithContext::destroy(this as *mut WithZoneMixinTestWithContext);
    }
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
        type_info: std::ptr::null(),
        slots: CodeStubAssemblerTestVtable {
            destroy: CodeStubAssemblerTest::destroy,
            delete: |p0| unsafe {
                CodeStubAssemblerTest::destroy(p0);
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
pub struct CodeStubAssemblerTestState {
    pub base: CodeAssemblerState,
}

impl CodeStubAssemblerTestState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeAssemblerState::destroy(this as *mut CodeAssemblerState); }
}

impl rt::Destroy for CodeStubAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerTestState) { CodeStubAssemblerTestState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerForTest {
    pub base: CodeStubAssembler,
}

impl CodeStubAssemblerForTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeStubAssemblerTestState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state as *mut CodeAssemblerState);
    }
}

impl rt::Destroy for CodeStubAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeStubAssemblerForTest) { CodeStubAssemblerForTest::destroy(this) }
}

impl CodeStubAssemblerTestState {
    pub unsafe fn construct(this: *mut Self, test: *mut CodeStubAssemblerTest) {
        CodeAssemblerState::construct(this as *mut CodeAssemblerState, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(test as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithContext::zone(test as *mut WithZoneMixinTestWithContext), &VoidDescriptor::new().base.base, CodeKind::FOR_TESTING, c"test".as_ptr(), builtin::NoBuiltinId);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestSmiTagTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestSmiTagTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(this as *mut CodeStubAssemblerTest));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let value = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 44);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_bitcast_word_to_tagged_signed(t_2.p(), {
                        is_int_ptr_constant(t.p(), 44 << (SMI_SHIFT_SIZE + SMI_TAG_SIZE));
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    TNode<Smi>,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherSmi,
                >(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"m.SmiTag(value)".as_ptr(),
                    &CodeStubAssembler::smi_tag(m as *mut CodeStubAssembler, value),
                );
            }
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
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_int_ptr_constant(t.p(), 44 >> (SMI_SHIFT_SIZE + SMI_TAG_SIZE));
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    TNode<IntPtrT>,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherIntPtrT,
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"m.SmiUntag(m.ReinterpretCast<Smi>(value))".as_ptr(),
                    &CodeStubAssembler::smi_untag(
                        m as *mut CodeStubAssembler,
                        CodeAssembler::reinterpret_cast::<Smi>(
                            &raw mut (*m).base.base_code_assembler,
                            value.to_node_ptr(),
                        ),
                    ),
                );
            }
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
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestSmiTagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrCodeStubAssemblerTestSmiTagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestSmiTagTest>>(
                    TestFactoryImplVtable::<CodeStubAssemblerTestSmiTagTest>::new_code_stub_assembler_test_smi_tag_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestSmiTagTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_SMI_TAG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestSmiTagTestVtable {
        destroy: CodeStubAssemblerTestSmiTagTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestSmiTagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestSmiTagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestIntPtrMaxTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestIntPtrMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(this as *mut CodeStubAssemblerTest));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let a = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 100);
        let b = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 1);
        let z = CodeStubAssembler::int_ptr_max(m as *mut CodeStubAssembler, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_int_ptr_constant(t.p(), 100);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    TNode<IntPtrT>,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherIntPtrT,
                >(&raw mut gtest_ar, t_2.live(), c"z".as_ptr(), &raw const z);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_int_ptr_max_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestIntPtrMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntPtrMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrCodeStubAssemblerTestIntPtrMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestIntPtrMaxTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestIntPtrMaxTest>::new_code_stub_assembler_test_int_ptr_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestIntPtrMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_INT_PTR_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestIntPtrMaxTestVtable {
        destroy: CodeStubAssemblerTestIntPtrMaxTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestIntPtrMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestIntPtrMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestIntPtrMinTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestIntPtrMinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(state = CodeStubAssemblerTestState::construct(this as *mut CodeStubAssemblerTest));
        rt::object!(m = CodeStubAssemblerForTest::construct(state));
        let a = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 100);
        let b = CodeAssembler::int_ptr_constant(&raw mut (*m).base.base_code_assembler, 1);
        let z = CodeStubAssembler::int_ptr_min(m as *mut CodeStubAssembler, a, b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                    is_int_ptr_constant(t.p(), 1);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    TNode<IntPtrT>,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherIntPtrT,
                >(&raw mut gtest_ar, t_2.live(), c"z".as_ptr(), &raw const z);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_int_ptr_min_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestIntPtrMinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntPtrMin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrCodeStubAssemblerTestIntPtrMinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestIntPtrMinTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestIntPtrMinTest>::new_code_stub_assembler_test_int_ptr_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestIntPtrMinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_INT_PTR_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestIntPtrMinTestVtable {
        destroy: CodeStubAssemblerTestIntPtrMinTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestIntPtrMinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestIntPtrMinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn expect_array_lists_equal(array1: DirectHandle<ArrayList>, array2: DirectHandle<ArrayList>) {
    let array1_len =
        *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(array1.arrow().arrow().arrow()));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_strong_alias::<HeapObjectSizeTag>(
            &raw mut gtest_ar,
            c"array1->capacity()".as_ptr(),
            c"array2->capacity()".as_ptr(),
            &TaggedArrayBaseArrayList::capacity(array1.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList),
            &TaggedArrayBaseArrayList::capacity(array2.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList),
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
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                    68,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_u32(
            &raw mut gtest_ar,
            c"array1_len".as_ptr(),
            c"array2->ulength().value()".as_ptr(),
            &raw const array1_len,
            StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(array2.arrow().arrow().arrow())),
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
                    c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                    69,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..array1_len {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedObject, TaggedObject>(
                &raw mut gtest_ar,
                c"array1->get(i)".as_ptr(),
                c"array2->get(i)".as_ptr(),
                &TaggedArrayBaseArrayList::get(array1.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList, i),
                &TaggedArrayBaseArrayList::get(array2.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList, i),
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
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(tester = CodeAssemblerTester::construct_with_parameter_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), js_parameter_count(0), c"test".as_ptr()));
            rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
            let array = CodeStubAssembler::allocate_array_list(
                assembler,
                CodeAssembler::uint32_constant(assembler as *mut CodeAssembler, l),
            );
            CodeStubAssembler::array_list_set(
                assembler,
                array,
                CodeAssembler::uint32_constant(assembler as *mut CodeAssembler, 0),
                TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(assembler)),
            );
            CodeAssembler::return_(assembler as *mut CodeAssembler, TNode::<Object>::from_t_node_array_list(array));
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
        };
        let array1 = ArrayList::make_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), l, AllocationType::Young);
        rt::local!(ft = FunctionTester::construct_with_code(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), allocate_arraylist_in_csa, 0));
        let array2 = FunctionTester::call_checked::<ArrayList>(ft);
        expect_array_lists_equal(array1, array2);
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_allocate_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestArrayListAllocateEquivalentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArrayListAllocateEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrCodeStubAssemblerTestArrayListAllocateEquivalentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestArrayListAllocateEquivalentTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestArrayListAllocateEquivalentTest>::new_code_stub_assembler_test_array_list_allocate_equivalent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestArrayListAllocateEquivalentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ALLOCATE_EQUIVALENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestArrayListAllocateEquivalentTestVtable {
        destroy: CodeStubAssemblerTestArrayListAllocateEquivalentTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestArrayListAllocateEquivalentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestArrayListAllocateEquivalentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListAddEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestArrayListAddEquivalentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(tester = CodeAssemblerTester::construct_with_parameter_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), js_parameter_count(0), c"test".as_ptr()));
            rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
            let mut array = CodeStubAssembler::allocate_array_list(
                assembler,
                CodeAssembler::uint32_constant(assembler as *mut CodeAssembler, l),
            );
            array = CodeStubAssembler::array_list_add(
                assembler,
                array,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 0)),
            );
            array = CodeStubAssembler::array_list_add(
                assembler,
                array,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 1)),
            );
            array = CodeStubAssembler::array_list_add(
                assembler,
                array,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 2)),
            );
            array = CodeStubAssembler::array_list_add(
                assembler,
                array,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 3)),
            );
            array = CodeStubAssembler::array_list_add(
                assembler,
                array,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 4)),
            );
            CodeAssembler::return_(assembler as *mut CodeAssembler, TNode::<Object>::from_t_node_array_list(array));
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
        };
        let mut array1 = ArrayList::make_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), l, AllocationType::Young);
        for i in 0..5i32 {
            array1 = ArrayList::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), array1, Smi::from_int(i), AllocationType::Young);
        }
        rt::local!(ft = FunctionTester::construct_with_code(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), allocate_arraylist_in_csa, 0));
        let list2 = FunctionTester::call_checked::<ArrayList>(ft);
        expect_array_lists_equal(array1, list2);
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_add_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestArrayListAddEquivalentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArrayListAddEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrCodeStubAssemblerTestArrayListAddEquivalentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestArrayListAddEquivalentTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestArrayListAddEquivalentTest>::new_code_stub_assembler_test_array_list_add_equivalent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestArrayListAddEquivalentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ADD_EQUIVALENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestArrayListAddEquivalentTestVtable {
        destroy: CodeStubAssemblerTestArrayListAddEquivalentTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestArrayListAddEquivalentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestArrayListAddEquivalentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestArrayListElementsEquivalentTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestArrayListElementsEquivalentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let l: u32 = 1;
        // Tests that the CSA implementation of ArrayList behave the same as the C++
        // implementation.
        let allocate_arraylist_in_csa: DirectHandle<Code> = {
            rt::object!(tester = CodeAssemblerTester::construct_with_parameter_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), js_parameter_count(0), c"test".as_ptr()));
            rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
            let mut list = CodeStubAssembler::allocate_array_list(
                assembler,
                CodeAssembler::uint32_constant(assembler as *mut CodeAssembler, l),
            );
            list = CodeStubAssembler::array_list_add(
                assembler,
                list,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 0)),
            );
            list = CodeStubAssembler::array_list_add(
                assembler,
                list,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 1)),
            );
            list = CodeStubAssembler::array_list_add(
                assembler,
                list,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 2)),
            );
            list = CodeStubAssembler::array_list_add(
                assembler,
                list,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 3)),
            );
            list = CodeStubAssembler::array_list_add(
                assembler,
                list,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(assembler as *mut CodeAssembler, 4)),
            );
            CodeAssembler::return_(
                assembler as *mut CodeAssembler,
                TNode::<Object>::from_t_node_fixed_array(CodeStubAssembler::array_list_elements(assembler, list)),
            );
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
        };
        let mut array1 = ArrayList::make_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), l, AllocationType::Young);
        for i in 0..5i32 {
            array1 = ArrayList::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), array1, Smi::from_int(i), AllocationType::Young);
        }
        let elements1 = ArrayList::to_fixed_array(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), array1, AllocationType::Young);
        rt::local!(ft = FunctionTester::construct_with_code(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), allocate_arraylist_in_csa, 0));
        let elements2 = FunctionTester::call_checked::<FixedArray>(ft);
        let elements1_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            elements1.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let elements2_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::length(
            elements2.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"elements1_len".as_ptr(),
                c"elements2_len".as_ptr(),
                &raw const elements1_len,
                &raw const elements2_len,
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
                        c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..elements1_len {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TaggedObject, TaggedObject>(
                    &raw mut gtest_ar,
                    c"elements1->get(i)".as_ptr(),
                    c"elements2->get(i)".as_ptr(),
                    &<TaggedArrayBase<FixedArray, Object>>::get(
                        elements1.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    &<TaggedArrayBase<FixedArray, Object>>::get(
                        elements2.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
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
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            157,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_array_list_elements_equivalent_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestArrayListElementsEquivalentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArrayListElementsEquivalent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    126,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                126,
            ),
            UniquePtrCodeStubAssemblerTestArrayListElementsEquivalentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestArrayListElementsEquivalentTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestArrayListElementsEquivalentTest>::new_code_stub_assembler_test_array_list_elements_equivalent_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeStubAssemblerTestArrayListElementsEquivalentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_ARRAY_LIST_ELEMENTS_EQUIVALENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestArrayListElementsEquivalentTestVtable {
        destroy: CodeStubAssemblerTestArrayListElementsEquivalentTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestArrayListElementsEquivalentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestArrayListElementsEquivalentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    pub base: CodeStubAssemblerTest,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let code: DirectHandle<Code> = {
            rt::object!(tester = CodeAssemblerTester::construct_with_parameter_count(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), js_parameter_count(0), c"test".as_ptr()));
            rt::object!(assembler = CodeStubAssembler::construct(CodeAssemblerTester::state(tester)));
            let mut weak_undef = TNode::<UnionHeapObject>::from_t_node_heap_object_weak(CodeStubAssembler::make_weak(
                assembler,
                TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(assembler)),
            ));
            // Without short-circuiting, CAST(weak_undef) in the un-taken branches would
            // fail the CSA_DCHECK in CAST(MaybeObject).
            let and_false: TNode<BoolT> = {
                rt::temp!(t, function_2<TNode<BoolT>>);
                CodeStubAssembler::logical_and_fn(assembler, CodeStubAssembler::is_strong(assembler, weak_undef), {
                    function_2::<TNode<BoolT>>::construct::<
                        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure,
                    >(
                        t.p(),
                        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
                            assembler,
                            weak_undef: &raw mut weak_undef,
                        },
                    );
                    t.live()
                })
            };
            let or_true: TNode<BoolT> = {
                rt::temp!(t, function_2<TNode<BoolT>>);
                CodeStubAssembler::logical_or(
                    assembler,
                    CodeStubAssembler::is_weak_or_cleared(assembler, weak_undef),
                    {
                        function_2::<TNode<BoolT>>::construct::<
                            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2,
                        >(
                            t.p(),
                            CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
                                assembler,
                                weak_undef: &raw mut weak_undef,
                            },
                        );
                        t.live()
                    },
                )
            };
            let any_true = CodeStubAssembler::logical_any_test_body_closure(
                assembler,
                CodeStubAssembler::is_strong(assembler, weak_undef),
                &mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
                &mut CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4 {
                    assembler,
                    weak_undef: &raw mut weak_undef,
                },
            );
            let ok = CodeStubAssembler::logical_and(
                assembler,
                CodeAssembler::word32_binary_not(
                    assembler as *mut CodeAssembler,
                    TNode::<Word32T>::from_t_node(and_false),
                ),
                CodeStubAssembler::logical_and(assembler, or_true, any_true),
            );
            CodeAssembler::return_(
                assembler as *mut CodeAssembler,
                TNode::<Object>::from_t_node_boolean(CodeStubAssembler::select_boolean_constant(assembler, ok)),
            );
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_close_and_escape(tester))
        };
        rt::local!(ft = FunctionTester::construct_with_code(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), code, 0));
        let result = FunctionTester::call_checked::<Oddball>(ft);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_true(result.deref().base)),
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
                            __data: c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsTrue(*result)".as_ptr(),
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

pub static CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_stub_assembler_test_short_circuit_logical_ops_test_test_info() {
    *CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeStubAssemblerTestShortCircuitLogicalOpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeStubAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShortCircuitLogicalOps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    161,
                );
                t_2.live()
            },
            get_type_id_code_stub_assembler_test(),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            SuiteApiResolver::<CodeStubAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-stub-assembler-unittest.cc".as_ptr(),
                161,
            ),
            UniquePtrCodeStubAssemblerTestShortCircuitLogicalOpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeStubAssemblerTestShortCircuitLogicalOpsTest>>(TestFactoryImplVtable::<CodeStubAssemblerTestShortCircuitLogicalOpsTest>::new_code_stub_assembler_test_short_circuit_logical_ops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_undefined(
            (*this).assembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_512_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_undefined(
            (*this).assembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_309_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        rt::temp!(t, function_2<TNode<BoolT>>);
        CodeStubAssembler::logical_and_fn(
            (*this).assembler,
            CodeStubAssembler::is_strong((*this).assembler, *(*this).weak_undef),
            {
                function_2::<TNode<BoolT>>::construct::<CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3>(
                    t.p(),
                    CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
                        assembler: (*this).assembler,
                        weak_undef: (*this).weak_undef,
                    },
                );
                t.live()
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_undefined(
            (*this).assembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_weak_or_cleared((*this).assembler, *(*this).weak_undef)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4 {
    pub assembler: *mut CodeStubAssembler,
    pub weak_undef: *mut TNode<UnionHeapObject>,
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssembler::is_undefined(
            (*this).assembler,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                (*this).assembler as *mut CodeAssembler,
                *(*this).weak_undef,
                rt::EMPTY.as_ptr(),
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_472_VALUE.p() }),
        )
    }
}

impl CodeStubAssemblerTestShortCircuitLogicalOpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeStubAssemblerTest::construct(this as *mut CodeStubAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_STUB_ASSEMBLER_TEST_SHORT_CIRCUIT_LOGICAL_OPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssemblerTest::destroy(this as *mut CodeStubAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: CodeStubAssemblerTestShortCircuitLogicalOpsTestVtable {
        destroy: CodeStubAssemblerTestShortCircuitLogicalOpsTest::destroy,
        delete: |p0| unsafe {
            CodeStubAssemblerTestShortCircuitLogicalOpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeStubAssemblerTestShortCircuitLogicalOpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call<TNode<BoolT>, 0> for CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure::call(this)
    }
}

impl Call<TNode<BoolT>, 0> for CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_2::call(this)
    }
}

impl Call<TNode<BoolT>, 0> for CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeStubAssemblerTestShortCircuitLogicalOpsTestTestBodyClosure_3::call(this)
    }
}
