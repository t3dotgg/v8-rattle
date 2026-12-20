// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-assembler-unittest.cc

use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCodeAssemblerTestClearStaleDispatchHandleEntryTest, UniquePtrCodeAssemblerTestDeferredCodePhiHintsTest,
    UniquePtrCodeAssemblerTestExceptionHandlerTest, UniquePtrCodeAssemblerTestSimpleCallJSFunction0ArgTest,
    UniquePtrCodeAssemblerTestSimpleCallJSFunction1ArgTest, UniquePtrCodeAssemblerTestSimpleCallJSFunction2ArgTest,
    UniquePtrCodeAssemblerTestSimpleCallRuntime1ArgTest, UniquePtrCodeAssemblerTestSimpleCallRuntime2ArgTest,
    UniquePtrCodeAssemblerTestSimpleDoubleReturnTest, UniquePtrCodeAssemblerTestSimpleIntPtrReturnTest,
    UniquePtrCodeAssemblerTestSimpleSmiReturnTest, UniquePtrCodeAssemblerTestSimpleTailCallRuntime1ArgTest,
    UniquePtrCodeAssemblerTestSimpleTailCallRuntime2ArgTest, UniquePtrCodeAssemblerTestSplitEdgeBranchMergeTest,
    UniquePtrCodeAssemblerTestSplitEdgeSwitchMergeTest, UniquePtrCodeAssemblerTestStaticAssertTest,
    UniquePtrCodeAssemblerTestTestCodeAssemblerCodeCommentTest, UniquePtrCodeAssemblerTestTestOutOfScopeVariableTest,
    UniquePtrCodeAssemblerTestTestToConstantTest, UniquePtrCodeAssemblerTestVariableMerge1Test,
    UniquePtrCodeAssemblerTestVariableMerge2Test, UniquePtrCodeAssemblerTestVariableMerge3Test,
    UniquePtrCodeAssemblerTestVariableMergeBindFirstTest, UniquePtrCodeAssemblerTestVariableMergeSwitchTest, allocator,
    make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::opaque::{PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::logging::{check, check_eq, check_eq_3, cmp_eq_impl_t_node_node, cmp_eq_impl_t_node_t_node, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_MAP, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
    WordT,
};
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ConvertReceiverMode, GarbageCollectionReason, js_parameter_count,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerVariable,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::copies::base::logging::cmp_eq_impl_ir_opcode_value;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, True};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_144_VALUE, SOURCE_LOCATION_IMPL_209_VALUE, SOURCE_LOCATION_IMPL_527_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_int32_t;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn smi_tag(m: *mut CodeAssembler, value: TNode<IntPtrT>) -> TNode<Smi> {
    let mut constant_value: i32 = 0;
    if CodeAssembler::try_to_int32_constant(
        m,
        TNode::<IntegralT>::from_t_node_int_ptr_t(value),
        &raw mut constant_value,
    ) && Smi::is_valid::<i32>(constant_value)
    {
        return CodeAssembler::smi_constant_smi(m, Smi::from_int(constant_value));
    }
    CodeAssembler::bitcast_word_to_tagged_signed(
        m,
        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_shl(
            m,
            value,
            TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                m,
                (SMI_SHIFT_SIZE + SMI_TAG_SIZE) as isize,
            )),
        )),
    )
}

pub unsafe fn undefined_constant(m: *mut CodeAssembler) -> *mut Node {
    CodeAssembler::load_root(m, RootIndex::UndefinedValue).to_node_ptr()
}

pub unsafe fn load_object_field(
    m: *mut CodeAssembler,
    object: *mut Node,
    offset: i32,
    type_: MachineType,
) -> *mut Node {
    CodeAssembler::load_machine_type_with_offset(
        m,
        type_,
        object,
        CodeAssembler::int_ptr_constant(m, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize).to_node_ptr(),
    )
}

pub unsafe fn load_map(m: *mut CodeAssembler, object: *mut Node) -> *mut Node {
    load_object_field(m, object, JSObject::MAP_OFFSET, MachineType::AnyTagged())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleSmiReturnTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleSmiReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::return_(
            &raw mut m,
            TNode::<Object>::from_t_node_smi(smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 37))),
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        check_eq!(
            37,
            FunctionTester::call_checked::<Smi>(ft).deref_smi().value(),
            c"37 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleSmiReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleSmiReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrCodeAssemblerTestSimpleSmiReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleSmiReturnTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleSmiReturnTest>::new_code_assembler_test_simple_smi_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleSmiReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_SMI_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleSmiReturnTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleSmiReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_SMI_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleSmiReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleSmiReturnTestVtable {
        destroy: CodeAssemblerTestSimpleSmiReturnTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleSmiReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleSmiReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleIntPtrReturnTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleIntPtrReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let mut test: i32 = 0;
        CodeAssembler::return_(
            &raw mut m,
            CodeAssembler::bitcast_word_to_tagged(
                &raw mut m,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut m,
                    &raw mut test as usize as isize,
                )),
            ),
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
        check_eq_3!(
            &raw mut test as usize,
            result.to_handle_checked().deref_object().base.ptr(),
            c"reinterpret_cast<Address>(&test) == (*result.ToHandleChecked()).ptr()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_int_ptr_return_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleIntPtrReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleIntPtrReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrCodeAssemblerTestSimpleIntPtrReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleIntPtrReturnTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleIntPtrReturnTest>::new_code_assembler_test_simple_int_ptr_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleIntPtrReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleIntPtrReturnTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleIntPtrReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleIntPtrReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleIntPtrReturnTestVtable {
        destroy: CodeAssemblerTestSimpleIntPtrReturnTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleIntPtrReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleIntPtrReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleDoubleReturnTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleDoubleReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::return_(
            &raw mut m,
            TNode::<Object>::from_t_node_number(CodeAssembler::number_constant(&raw mut m, 0.5)),
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        let _cmp = cmp_eq_impl_f64(
            0.5,
            HeapNumber::value(FunctionTester::call_checked::<HeapNumber>(ft).arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"0.5 == ft.CallChecked<HeapNumber>()->value()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_double_return_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleDoubleReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDoubleReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrCodeAssemblerTestSimpleDoubleReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleDoubleReturnTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleDoubleReturnTest>::new_code_assembler_test_simple_double_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleDoubleReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleDoubleReturnTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleDoubleReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleDoubleReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleDoubleReturnTestVtable {
        destroy: CodeAssemblerTestSimpleDoubleReturnTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleDoubleReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleDoubleReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallRuntime1ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleCallRuntime1ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::heap_constant_no_hole::<Context>(
            &raw mut m,
            Handle::<Context>::from_handle::<NativeContext>(Isolate::native_context(isolate)),
        );
        let b = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 0));
        CodeAssembler::return_(
            &raw mut m,
            CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
                &raw mut m,
                FunctionId::IsSmi,
                TNode::<Object>::from_t_node_context(context),
                b,
            ),
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        check!(
            FunctionTester::call_checked::<Boolean>(ft).is_identical_to::<True>(FactoryBase::<Factory>::true_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_runtime1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleCallRuntime1ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrCodeAssemblerTestSimpleCallRuntime1ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleCallRuntime1ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleCallRuntime1ArgTest>::new_code_assembler_test_simple_call_runtime1_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleCallRuntime1ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallRuntime1ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime1ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleCallRuntime1ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleCallRuntime1ArgTestVtable {
        destroy: CodeAssemblerTestSimpleCallRuntime1ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleCallRuntime1ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleCallRuntime1ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::heap_constant_no_hole::<Context>(
            &raw mut m,
            Handle::<Context>::from_handle::<NativeContext>(Isolate::native_context(isolate)),
        );
        let b = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 0));
        CodeAssembler::tail_call_runtime_object_function_id::<Smi>(
            &raw mut m,
            FunctionId::IsSmi,
            TNode::<Object>::from_t_node_context(context),
            b,
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        check!(
            FunctionTester::call_checked::<Boolean>(ft).is_identical_to::<True>(FactoryBase::<Factory>::true_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_tail_call_runtime1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleTailCallRuntime1ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleTailCallRuntime1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrCodeAssemblerTestSimpleTailCallRuntime1ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleTailCallRuntime1ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleTailCallRuntime1ArgTest>::new_code_assembler_test_simple_tail_call_runtime1_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleTailCallRuntime1ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime1ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleTailCallRuntime1ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleTailCallRuntime1ArgTestVtable {
        destroy: CodeAssemblerTestSimpleTailCallRuntime1ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleTailCallRuntime1ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleTailCallRuntime1ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallRuntime2ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleCallRuntime2ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::heap_constant_no_hole::<Context>(
            &raw mut m,
            Handle::<Context>::from_handle::<NativeContext>(Isolate::native_context(isolate)),
        );
        let a = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 2));
        let b = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 4));
        CodeAssembler::return_(
            &raw mut m,
            CodeAssembler::call_runtime_function_id::<Smi, Smi, Object>(
                &raw mut m,
                FunctionId::Add,
                TNode::<Object>::from_t_node_context(context),
                a,
                b,
            ),
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        check_eq!(
            6,
            FunctionTester::call_checked::<Smi>(ft).deref_smi().value(),
            c"6 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_runtime2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleCallRuntime2ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrCodeAssemblerTestSimpleCallRuntime2ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleCallRuntime2ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleCallRuntime2ArgTest>::new_code_assembler_test_simple_call_runtime2_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleCallRuntime2ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallRuntime2ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleCallRuntime2ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleCallRuntime2ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleCallRuntime2ArgTestVtable {
        destroy: CodeAssemblerTestSimpleCallRuntime2ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleCallRuntime2ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleCallRuntime2ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let context = CodeAssembler::heap_constant_no_hole::<Context>(
            &raw mut m,
            Handle::<Context>::from_handle::<NativeContext>(Isolate::native_context(isolate)),
        );
        let a = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 2));
        let b = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 4));
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut m,
            FunctionId::Add,
            TNode::<Object>::from_t_node_context(context),
            a,
            b,
        );
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                0
            )
        );
        check_eq!(
            6,
            FunctionTester::call_checked::<Smi>(ft).deref_smi().value(),
            c"6 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_tail_call_runtime2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleTailCallRuntime2ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleTailCallRuntime2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                127,
            ),
            UniquePtrCodeAssemblerTestSimpleTailCallRuntime2ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleTailCallRuntime2ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleTailCallRuntime2ArgTest>::new_code_assembler_test_simple_tail_call_runtime2_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleTailCallRuntime2ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleTailCallRuntime2ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleTailCallRuntime2ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleTailCallRuntime2ArgTestVtable {
        destroy: CodeAssemblerTestSimpleTailCallRuntime2ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleTailCallRuntime2ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleTailCallRuntime2ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn create_sum_all_arguments_function(ft: *mut FunctionTester) -> Handle<JSFunction> {
    let source: *const i8 = c"(function() {\n  var sum = 0 + this;\n  for (var i = 0; i < arguments.length; i++) {\n    sum += arguments[i];\n  }\n  return sum;\n})".as_ptr();
    FunctionTester::new_function(ft, source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let num_params: i32 = 1;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let function = CodeAssembler::parameter_js_function(
            &raw mut m,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_209_VALUE.p() }),
        );
        let context = CodeAssembler::get_js_context_parameter(&raw mut m);
        let receiver = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 42));
        let result = TNode::<Object>::from_t_node_js_any(CodeAssembler::call_js_js_any(
            &raw mut m,
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::<Object>::from_t_node_js_function(function),
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(receiver),
        ));
        CodeAssembler::return_(&raw mut m, result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result =
            MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call_with_arg1_js_function(ft, sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), result.to_handle_checked().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function0_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleCallJSFunction0ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleCallJSFunction0Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    156,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                156,
            ),
            UniquePtrCodeAssemblerTestSimpleCallJSFunction0ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleCallJSFunction0ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleCallJSFunction0ArgTest>::new_code_assembler_test_simple_call_js_function0_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction0ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction0ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleCallJSFunction0ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction0ArgTestVtable {
        destroy: CodeAssemblerTestSimpleCallJSFunction0ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleCallJSFunction0ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleCallJSFunction0ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let num_params: i32 = 1;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let function = CodeAssembler::parameter_js_function(
            &raw mut m,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() }),
        );
        let context = CodeAssembler::get_js_context_parameter(&raw mut m);
        let receiver = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 42));
        let a = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 13));
        let result = TNode::<Object>::from_t_node_js_any(CodeAssembler::call_js::<Smi>(
            &raw mut m,
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::<Object>::from_t_node_js_function(function),
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(receiver),
            a,
        ));
        CodeAssembler::return_(&raw mut m, result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result =
            MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call_with_arg1_js_function(ft, sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(55), result.to_handle_checked().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(55) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleCallJSFunction1ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleCallJSFunction1Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrCodeAssemblerTestSimpleCallJSFunction1ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleCallJSFunction1ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleCallJSFunction1ArgTest>::new_code_assembler_test_simple_call_js_function1_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction1ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction1ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleCallJSFunction1ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction1ArgTestVtable {
        destroy: CodeAssemblerTestSimpleCallJSFunction1ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleCallJSFunction1ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleCallJSFunction1ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let num_params: i32 = 2;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let function = CodeAssembler::parameter_js_function(
            &raw mut m,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_527_VALUE.p() }),
        );
        let context = CodeAssembler::get_js_context_parameter(&raw mut m);
        let receiver = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 42));
        let a = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 13));
        let b = smi_tag(&raw mut m, CodeAssembler::int_ptr_constant(&raw mut m, 153));
        let result = TNode::<Object>::from_t_node_js_any(CodeAssembler::call_js_context::<Smi>(
            &raw mut m,
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::<Object>::from_t_node_js_function(function),
            TNode::<UnionHeapNumberBigInt>::from_t_node_smi(receiver),
            a,
            b,
        ));
        CodeAssembler::return_(&raw mut m, result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result =
            MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call_with_arg1_js_function(ft, sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(208), result.to_handle_checked().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(208) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSimpleCallJSFunction2ArgTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleCallJSFunction2Arg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrCodeAssemblerTestSimpleCallJSFunction2ArgTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSimpleCallJSFunction2ArgTest>>(TestFactoryImplVtable::<CodeAssemblerTestSimpleCallJSFunction2ArgTest>::new_code_assembler_test_simple_call_js_function2_arg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction2ArgTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSimpleCallJSFunction2ArgTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSimpleCallJSFunction2ArgTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction2ArgTestVtable {
        destroy: CodeAssemblerTestSimpleCallJSFunction2ArgTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSimpleCallJSFunction2ArgTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSimpleCallJSFunction2ArgTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge1Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestVariableMerge1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 =
                TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(&raw mut m)
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let temp = CodeAssembler::int32_constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp);
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l1,
            l2,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l1);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, l2);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, merge);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge1_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestVariableMerge1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariableMerge1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrCodeAssemblerTestVariableMerge1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestVariableMerge1Test>>(TestFactoryImplVtable::<CodeAssemblerTestVariableMerge1Test>::new_code_assembler_test_variable_merge1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestVariableMerge1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge1TestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test),
    pub delete: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test),
    pub set_up: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test),
    pub test_body: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test),
    pub setup: unsafe fn(*mut CodeAssemblerTestVariableMerge1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestVariableMerge1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestVariableMerge1TestVtable {
        destroy: CodeAssemblerTestVariableMerge1Test::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestVariableMerge1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestVariableMerge1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge2Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestVariableMerge2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 =
                TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(&raw mut m)
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let temp = CodeAssembler::int32_constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp);
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l1,
            l2,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l1);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, l2);
        let temp2 = CodeAssembler::int32_constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp2);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, merge);
        let _cmp = cmp_ne_impl_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge2_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestVariableMerge2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariableMerge2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrCodeAssemblerTestVariableMerge2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestVariableMerge2Test>>(TestFactoryImplVtable::<CodeAssemblerTestVariableMerge2Test>::new_code_assembler_test_variable_merge2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestVariableMerge2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge2TestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test),
    pub delete: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test),
    pub set_up: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test),
    pub test_body: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test),
    pub setup: unsafe fn(*mut CodeAssemblerTestVariableMerge2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestVariableMerge2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestVariableMerge2TestVtable {
        destroy: CodeAssemblerTestVariableMerge2Test::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestVariableMerge2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestVariableMerge2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge3Test {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestVariableMerge3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 =
                TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(&raw mut m)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var2 =
                TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(&raw mut m)
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let temp = CodeAssembler::int32_constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp);
        TypedCodeAssemblerVariable::<Int32T>::assign(var2, temp);
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l1,
            l2,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l1);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, l2);
        let temp2 = CodeAssembler::int32_constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp2);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, merge);
        let _cmp = cmp_ne_impl_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp");
        let _cmp = cmp_ne_impl_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp2");
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var2), temp);
        rt::check!(_cmp, v8_fatal, c"var2.value() == temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge3_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestVariableMerge3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariableMerge3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    265,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                265,
            ),
            UniquePtrCodeAssemblerTestVariableMerge3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestVariableMerge3Test>>(TestFactoryImplVtable::<CodeAssemblerTestVariableMerge3Test>::new_code_assembler_test_variable_merge3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestVariableMerge3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMerge3TestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test),
    pub delete: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test),
    pub set_up: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test),
    pub test_body: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test),
    pub setup: unsafe fn(*mut CodeAssemblerTestVariableMerge3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestVariableMerge3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestVariableMerge3TestVtable {
        destroy: CodeAssemblerTestVariableMerge3Test::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestVariableMerge3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestVariableMerge3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMergeBindFirstTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestVariableMergeBindFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 =
                TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(&raw mut m)
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            merge = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut m,
                var1 as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(end = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let temp = CodeAssembler::int32_constant(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp);
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l1,
            l2,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l1);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, merge);
        check!(
            TypedCodeAssemblerVariable::<Int32T>::value(var1).to_node_ptr() != temp.to_node_ptr(),
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable::<Int32T>::value(var1).to_node_ptr().is_null(),
            v8_fatal,
            c"(var1.value()) != nullptr"
        );
        CodeAssembler::goto(&raw mut m, end);
        CodeAssembler::bind(&raw mut m, l2);
        let temp2 = CodeAssembler::int32_constant(&raw mut m, 2);
        TypedCodeAssemblerVariable::<Int32T>::assign(var1, temp2);
        let _cmp = cmp_eq_impl_t_node_t_node::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var1), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, end);
        check!(
            TypedCodeAssemblerVariable::<Int32T>::value(var1).to_node_ptr() != temp.to_node_ptr(),
            c"var1.value() != temp"
        );
        rt::check!(
            !TypedCodeAssemblerVariable::<Int32T>::value(var1).to_node_ptr().is_null(),
            v8_fatal,
            c"(var1.value()) != nullptr"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge_bind_first_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestVariableMergeBindFirstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariableMergeBindFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                290,
            ),
            UniquePtrCodeAssemblerTestVariableMergeBindFirstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestVariableMergeBindFirstTest>>(TestFactoryImplVtable::<CodeAssemblerTestVariableMergeBindFirstTest>::new_code_assembler_test_variable_merge_bind_first_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestVariableMergeBindFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMergeBindFirstTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestVariableMergeBindFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestVariableMergeBindFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestVariableMergeBindFirstTestVtable {
        destroy: CodeAssemblerTestVariableMergeBindFirstTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestVariableMergeBindFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestVariableMergeBindFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMergeSwitchTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestVariableMergeSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var1 =
                TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(&raw mut m)
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(default_label = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let mut labels: [*mut CodeAssemblerLabel; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        let temp1 = CodeAssembler::smi_constant_i32(&raw mut m, 0);
        TypedCodeAssemblerVariable::<Smi>::assign(var1, temp1);
        CodeAssembler::switch_i32(
            &raw mut m,
            CodeAssembler::int32_constant(&raw mut m, 2).to_node_ptr(),
            default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::bind(&raw mut m, l1);
        let _cmp = cmp_eq_impl_t_node_t_node::<Smi>(temp1, TypedCodeAssemblerVariable::<Smi>::value(var1));
        rt::check!(_cmp, v8_fatal, c"temp1 == var1.value()");
        CodeAssembler::return_(&raw mut m, TNode::<Object>::from_t_node_smi(temp1));
        CodeAssembler::bind(&raw mut m, l2);
        let _cmp = cmp_eq_impl_t_node_t_node::<Smi>(temp1, TypedCodeAssemblerVariable::<Smi>::value(var1));
        rt::check!(_cmp, v8_fatal, c"temp1 == var1.value()");
        let temp2 = CodeAssembler::smi_constant_i32(&raw mut m, 7);
        TypedCodeAssemblerVariable::<Smi>::assign(var1, temp2);
        CodeAssembler::goto(&raw mut m, default_label);
        CodeAssembler::bind(&raw mut m, default_label);
        let _cmp = cmp_eq_impl_ir_opcode_value(
            IrOpcodeValue::Phi,
            Node::opcode(TypedCodeAssemblerVariable::<Smi>::value(var1).to_node_ptr()),
        );
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kPhi == (*var1.value()).opcode()");
        check_eq!(
            2,
            Operator::value_input_count(Node::op(TypedCodeAssemblerVariable::<Smi>::value(var1).to_node_ptr())),
            c"2 == (*var1.value()).op()->ValueInputCount()"
        );
        let _cmp = cmp_eq_impl_t_node_node::<Smi>(
            temp1,
            NodeProperties::get_value_input(TypedCodeAssemblerVariable::<Smi>::value(var1).to_node_ptr(), 0),
        );
        rt::check!(_cmp, v8_fatal, c"temp1 == NodeProperties::GetValueInput(var1.value(), 0)");
        let _cmp = cmp_eq_impl_t_node_node::<Smi>(
            temp2,
            NodeProperties::get_value_input(TypedCodeAssemblerVariable::<Smi>::value(var1).to_node_ptr(), 1),
        );
        rt::check!(_cmp, v8_fatal, c"temp2 == NodeProperties::GetValueInput(var1.value(), 1)");
        CodeAssembler::return_(&raw mut m, TNode::<Object>::from_t_node_smi(temp1));
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge_switch_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestVariableMergeSwitchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VariableMergeSwitch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                316,
            ),
            UniquePtrCodeAssemblerTestVariableMergeSwitchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestVariableMergeSwitchTest>>(TestFactoryImplVtable::<CodeAssemblerTestVariableMergeSwitchTest>::new_code_assembler_test_variable_merge_switch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestVariableMergeSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestVariableMergeSwitchTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestVariableMergeSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestVariableMergeSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestVariableMergeSwitchTestVtable {
        destroy: CodeAssemblerTestVariableMergeSwitchTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestVariableMergeSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestVariableMergeSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSplitEdgeBranchMergeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSplitEdgeBranchMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l1,
            merge,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l1);
        CodeAssembler::goto(&raw mut m, merge);
        CodeAssembler::bind(&raw mut m, merge);
        use_2!(Use::new::<Handle<Code>>(&mut CodeAssemblerTester::generate_code(asm_tester)));
    }
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_split_edge_branch_merge_test_test_info() {
    *CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSplitEdgeBranchMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitEdgeBranchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrCodeAssemblerTestSplitEdgeBranchMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSplitEdgeBranchMergeTest>>(TestFactoryImplVtable::<CodeAssemblerTestSplitEdgeBranchMergeTest>::new_code_assembler_test_split_edge_branch_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSplitEdgeBranchMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSplitEdgeBranchMergeTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSplitEdgeBranchMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSplitEdgeBranchMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSplitEdgeBranchMergeTestVtable {
        destroy: CodeAssemblerTestSplitEdgeBranchMergeTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSplitEdgeBranchMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSplitEdgeBranchMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSplitEdgeSwitchMergeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestSplitEdgeSwitchMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(l1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(l3 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(default_label = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        let mut labels: [*mut CodeAssemblerLabel; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::int32_constant(&raw mut m, 1)),
            l3,
            l1,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, l3);
        CodeAssembler::switch_i32(
            &raw mut m,
            CodeAssembler::int32_constant(&raw mut m, 2).to_node_ptr(),
            default_label,
            &raw mut values as *const i32,
            &raw mut labels as *mut *mut CodeAssemblerLabel,
            2,
        );
        CodeAssembler::bind(&raw mut m, l1);
        CodeAssembler::goto(&raw mut m, l2);
        CodeAssembler::bind(&raw mut m, l2);
        CodeAssembler::goto(&raw mut m, default_label);
        CodeAssembler::bind(&raw mut m, default_label);
        use_2!(Use::new::<Handle<Code>>(&mut CodeAssemblerTester::generate_code(asm_tester)));
    }
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_split_edge_switch_merge_test_test_info() {
    *CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestSplitEdgeSwitchMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitEdgeSwitchMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                355,
            ),
            UniquePtrCodeAssemblerTestSplitEdgeSwitchMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestSplitEdgeSwitchMergeTest>>(TestFactoryImplVtable::<CodeAssemblerTestSplitEdgeSwitchMergeTest>::new_code_assembler_test_split_edge_switch_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestSplitEdgeSwitchMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSplitEdgeSwitchMergeTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestSplitEdgeSwitchMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestSplitEdgeSwitchMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestSplitEdgeSwitchMergeTestVtable {
        destroy: CodeAssemblerTestSplitEdgeSwitchMergeTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestSplitEdgeSwitchMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestSplitEdgeSwitchMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestToConstantTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestTestToConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        let mut value32: i32 = 0;
        let mut value64: isize = 0;
        let a = CodeAssembler::int32_constant(&raw mut m, 5);
        check!(
            CodeAssembler::try_to_int32_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int32_t(a),
                &raw mut value32
            ),
            c"m.TryToInt32Constant(a, &value32)"
        );
        check!(
            CodeAssembler::try_to_int64_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int32_t(a),
                &raw mut value64
            ),
            c"m.TryToInt64Constant(a, &value64)"
        );
        let mut b = CodeAssembler::int64_constant(&raw mut m, 1 << 32);
        check!(
            !CodeAssembler::try_to_int32_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int64_t(b),
                &raw mut value32
            ),
            c"!m.TryToInt32Constant(b, &value32)"
        );
        check!(
            CodeAssembler::try_to_int64_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int64_t(b),
                &raw mut value64
            ),
            c"m.TryToInt64Constant(b, &value64)"
        );
        b = CodeAssembler::int64_constant(&raw mut m, 13);
        check!(
            CodeAssembler::try_to_int32_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int64_t(b),
                &raw mut value32
            ),
            c"m.TryToInt32Constant(b, &value32)"
        );
        check!(
            CodeAssembler::try_to_int64_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int64_t(b),
                &raw mut value64
            ),
            c"m.TryToInt64Constant(b, &value64)"
        );
        let c = CodeAssembler::word32_shl(
            &raw mut m,
            CodeAssembler::int32_constant(&raw mut m, 13),
            CodeAssembler::int32_constant(&raw mut m, 14),
        );
        check!(
            !CodeAssembler::try_to_int32_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int32_t(c),
                &raw mut value32
            ),
            c"!m.TryToInt32Constant(c, &value32)"
        );
        check!(
            !CodeAssembler::try_to_int64_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int32_t(c),
                &raw mut value64
            ),
            c"!m.TryToInt64Constant(c, &value64)"
        );
        let d = CodeAssembler::reinterpret_cast::<IntPtrT>(&raw mut m, undefined_constant(&raw mut m));
        check!(
            !CodeAssembler::try_to_int32_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int_ptr_t(d),
                &raw mut value32
            ),
            c"!m.TryToInt32Constant(d, &value32)"
        );
        check!(
            !CodeAssembler::try_to_int64_constant(
                &raw mut m,
                TNode::<IntegralT>::from_t_node_int_ptr_t(d),
                &raw mut value64
            ),
            c"!m.TryToInt64Constant(d, &value64)"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_to_constant_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestTestToConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestToConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    373,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                373,
            ),
            UniquePtrCodeAssemblerTestTestToConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestTestToConstantTest>>(TestFactoryImplVtable::<CodeAssemblerTestTestToConstantTest>::new_code_assembler_test_test_to_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestTestToConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestToConstantTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestTestToConstantTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestTestToConstantTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestTestToConstantTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestTestToConstantTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestTestToConstantTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestTestToConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestTestToConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestTestToConstantTestVtable {
        destroy: CodeAssemblerTestTestToConstantTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestTestToConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestTestToConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestDeferredCodePhiHintsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestDeferredCodePhiHintsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(block1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::Deferred));
        CodeAssembler::goto(&raw mut m, block1);
        CodeAssembler::bind(&raw mut m, block1);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                var_object = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                    &raw mut m
                )
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut m,
                    var_object as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            TypedCodeAssemblerVariable::<Map>::assign(
                var_object,
                <CodeAssemblerCheckedNode<Object, false>>::to_map_t_node(&mut CodeAssembler::cast(
                    &raw mut m,
                    load_map(&raw mut m, CodeAssembler::smi_constant_i32(&raw mut m, 0).to_node_ptr()),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut m, loop_);
            CodeAssembler::bind(&raw mut m, loop_);
            let map = <CodeAssemblerCheckedNode<Object, false>>::to_map_t_node(&mut CodeAssembler::cast(
                &raw mut m,
                load_map(&raw mut m, TypedCodeAssemblerVariable::<Map>::value(var_object).to_node_ptr()),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable::<Map>::assign(var_object, map);
            CodeAssembler::goto(&raw mut m, loop_);
        }
        check!(!CodeAssemblerTester::generate_code(asm_tester).base.is_null(), c"!asm_tester.GenerateCode().is_null()");
    }
}

pub static CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_deferred_code_phi_hints_test_test_info() {
    *CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestDeferredCodePhiHintsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeferredCodePhiHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrCodeAssemblerTestDeferredCodePhiHintsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestDeferredCodePhiHintsTest>>(TestFactoryImplVtable::<CodeAssemblerTestDeferredCodePhiHintsTest>::new_code_assembler_test_deferred_code_phi_hints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestDeferredCodePhiHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestDeferredCodePhiHintsTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestDeferredCodePhiHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestDeferredCodePhiHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestDeferredCodePhiHintsTestVtable {
        destroy: CodeAssemblerTestDeferredCodePhiHintsTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestDeferredCodePhiHintsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestDeferredCodePhiHintsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestOutOfScopeVariableTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestTestOutOfScopeVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(block1 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(block2 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(block3 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        rt::object!(block4 = CodeAssemblerLabel::construct(&raw mut m, CodeAssemblerLabelType::NonDeferred));
        CodeAssembler::branch_integral_t(
            &raw mut m,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut m,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                    &raw mut m,
                    CodeAssembler::unchecked_parameter::<UnionObject>(&raw mut m, 0),
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(&raw mut m, 0)),
            )),
            block1,
            block4,
            BranchHint::None,
        );
        CodeAssembler::bind(&raw mut m, block4);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_object = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut m)
            );
            CodeAssembler::branch_integral_t(
                &raw mut m,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut m,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
                        &raw mut m,
                        CodeAssembler::unchecked_parameter::<UnionObject>(&raw mut m, 0),
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(&raw mut m, 0)),
                )),
                block2,
                block3,
                BranchHint::None,
            );
            CodeAssembler::bind(&raw mut m, block2);
            TypedCodeAssemblerVariable::<IntPtrT>::assign(var_object, CodeAssembler::int_ptr_constant(&raw mut m, 55));
            CodeAssembler::goto(&raw mut m, block1);
            CodeAssembler::bind(&raw mut m, block3);
            TypedCodeAssemblerVariable::<IntPtrT>::assign(var_object, CodeAssembler::int_ptr_constant(&raw mut m, 66));
            CodeAssembler::goto(&raw mut m, block1);
        }
        CodeAssembler::bind(&raw mut m, block1);
        check!(!CodeAssemblerTester::generate_code(asm_tester).base.is_null(), c"!asm_tester.GenerateCode().is_null()");
    }
}

pub static CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_out_of_scope_variable_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestTestOutOfScopeVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestOutOfScopeVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                422,
            ),
            UniquePtrCodeAssemblerTestTestOutOfScopeVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestTestOutOfScopeVariableTest>>(TestFactoryImplVtable::<CodeAssemblerTestTestOutOfScopeVariableTest>::new_code_assembler_test_test_out_of_scope_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestTestOutOfScopeVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestOutOfScopeVariableTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestTestOutOfScopeVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestTestOutOfScopeVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestTestOutOfScopeVariableTestVtable {
        destroy: CodeAssemblerTestTestOutOfScopeVariableTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestTestOutOfScopeVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestTestOutOfScopeVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestExceptionHandlerTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestExceptionHandlerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let num_params: i32 = 0;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".as_ptr()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(&raw mut m, 0)), &raw mut m
            )
        );
        rt::object!(
            exception = CodeAssemblerLabel::construct_with_vars(
                &raw mut m,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1
                },
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(handler = ScopedExceptionHandler::construct_code_assembler_label(&raw mut m, exception, var));
            let context = CodeAssembler::heap_constant_no_hole::<Context>(
                &raw mut m,
                Handle::<Context>::from_handle::<NativeContext>(Isolate::native_context(isolate)),
            );
            CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
                &raw mut m,
                FunctionId::Throw,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::smi_constant_i32(&raw mut m, 2),
            );
        }
        CodeAssembler::return_(
            &raw mut m,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(&raw mut m, 1)),
        );
        CodeAssembler::bind(&raw mut m, exception);
        CodeAssembler::return_(&raw mut m, TypedCodeAssemblerVariable::<Object>::value(var));
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
                num_params
            )
        );
        check_eq!(
            2,
            FunctionTester::call_checked::<Smi>(ft).deref_smi().value(),
            c"2 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_exception_handler_test_test_info() {
    *CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestExceptionHandlerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExceptionHandler".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrCodeAssemblerTestExceptionHandlerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestExceptionHandlerTest>>(TestFactoryImplVtable::<CodeAssemblerTestExceptionHandlerTest>::new_code_assembler_test_exception_handler_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestExceptionHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestExceptionHandlerTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestExceptionHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestExceptionHandlerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestExceptionHandlerTestVtable {
        destroy: CodeAssemblerTestExceptionHandlerTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestExceptionHandlerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestExceptionHandlerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_code_assembler_code_comment_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestTestCodeAssemblerCodeCommentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestCodeAssemblerCodeComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                477,
            ),
            UniquePtrCodeAssemblerTestTestCodeAssemblerCodeCommentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestTestCodeAssemblerCodeCommentTest>>(TestFactoryImplVtable::<CodeAssemblerTestTestCodeAssemblerCodeCommentTest>::new_code_assembler_test_test_code_assembler_code_comment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestTestCodeAssemblerCodeCommentTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestTestCodeAssemblerCodeCommentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestTestCodeAssemblerCodeCommentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestTestCodeAssemblerCodeCommentTestVtable {
        destroy: CodeAssemblerTestTestCodeAssemblerCodeCommentTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestTestCodeAssemblerCodeCommentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestTestCodeAssemblerCodeCommentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestStaticAssertTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestStaticAssertTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
        CodeAssembler::static_assert(
            &raw mut m,
            CodeAssembler::reinterpret_cast::<BoolT>(
                &raw mut m,
                CodeAssembler::int32_constant(&raw mut m, 1).to_node_ptr(),
            ),
            c"unknown position".as_ptr(),
        );
        use_2!(Use::new::<Handle<Code>>(&mut CodeAssemblerTester::generate_code(asm_tester)));
    }
}

pub static CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_static_assert_test_test_info() {
    *CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestStaticAssertTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StaticAssert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                503,
            ),
            UniquePtrCodeAssemblerTestStaticAssertTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestStaticAssertTest>>(TestFactoryImplVtable::<CodeAssemblerTestStaticAssertTest>::new_code_assembler_test_static_assert_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestStaticAssertTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestStaticAssertTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestStaticAssertTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestStaticAssertTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestStaticAssertTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestStaticAssertTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestStaticAssertTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestStaticAssertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestStaticAssertTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestStaticAssertTestVtable {
        destroy: CodeAssemblerTestStaticAssertTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestStaticAssertTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestStaticAssertTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _outer = rt::scoped(HandleScope::new(isolate));
        // This handle will keep alive the old optimized code below.
        let mut old_code: DirectHandle<Code>;
        {
            rt::scoped!(HandleScope, inner = HandleScope::new(isolate));
            let new_code: DirectHandle<Code> = {
                rt::object!(
                    asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                        isolate,
                        js_parameter_count(1),
                        c"test".as_ptr()
                    )
                );
                rt::scoped!(CodeAssembler, m = CodeAssembler::new(CodeAssemblerTester::state(asm_tester)));
                CodeAssembler::return_(
                    &raw mut m,
                    TNode::<Object>::from_t_node_smi(smi_tag(
                        &raw mut m,
                        CodeAssembler::int_ptr_constant(&raw mut m, 42),
                    )),
                );
                DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code_close_and_escape(asm_tester))
            };
            let source: *const i8 = c"(function (a) {})".as_ptr();
            let function: Handle<JSFunction> = {
                rt::local!(t = FunctionTester::construct(isolate, source, 0));
                (*t).function
            };
            old_code = direct_handle_tagged::<Tagged<Code>, Code>(
                JSFunction::code(function.arrow().arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
                isolate,
            );
            JSFunction::update_code(
                function.arrow().arrow(),
                isolate,
                new_code.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            old_code = HandleScope::close_and_escape_direct_handle::<Code>(&raw mut inner, old_code);
            // The function has been updated with new code. The entry in the dispatch
            // handle table now points to the new code. However, both the function and
            // the new code object are not reachable after this scope closes and will
            // be reclaimed by the GC. On the other hand, the old code escapes and
            // will not be reclaimed.
        }
        // The GC should correctly clear the stale dispatch table entry.
        Heap::collect_garbage(
            Isolate::heap(isolate),
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
        );
    }
}

pub static CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_clear_stale_dispatch_handle_entry_test_test_info() {
    *CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeAssemblerTestClearStaleDispatchHandleEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearStaleDispatchHandleEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrCodeAssemblerTestClearStaleDispatchHandleEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeAssemblerTestClearStaleDispatchHandleEntryTest>>(TestFactoryImplVtable::<CodeAssemblerTestClearStaleDispatchHandleEntryTest>::new_code_assembler_test_clear_stale_dispatch_handle_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestClearStaleDispatchHandleEntryTestVtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest),
    pub delete: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest),
    pub set_up: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest),
    pub tear_down: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest),
    pub test_body: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest),
    pub setup: unsafe fn(*mut CodeAssemblerTestClearStaleDispatchHandleEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTestClearStaleDispatchHandleEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTestClearStaleDispatchHandleEntryTestVtable {
        destroy: CodeAssemblerTestClearStaleDispatchHandleEntryTest::destroy,
        delete: |p0| unsafe {
            CodeAssemblerTestClearStaleDispatchHandleEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeAssemblerTestClearStaleDispatchHandleEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
