// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/code-assembler-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_t_node_node, cmp_eq_impl_t_node_t_node, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_MAP, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ConvertReceiverMode, GarbageCollectionReason, js_parameter_count,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::UnionHeapObject;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_125_VALUE, SOURCE_LOCATION_IMPL_43_VALUE, SOURCE_LOCATION_IMPL_602_VALUE,
};
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_int32_t;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn smi_tag(m: Ptr<CodeAssembler>, value: TNode<IntPtrT>) -> TNode<Smi> {
    let mut constant_value: i32 = 0;
    if m.try_to_int32_constant(TNode::from_t_node_int_ptr_t(value), constant_value.p()) && Smi::is_valid(constant_value)
    {
        return m.smi_constant_smi(Smi::from_int(constant_value));
    }
    m.bitcast_word_to_tagged_signed(TNode::from_t_node_int_ptr_t(
        m.word_shl(value, TNode::from_t_node_int_ptr_t(m.int_ptr_constant((SMI_SHIFT_SIZE + SMI_TAG_SIZE) as isize))),
    ))
}

pub unsafe fn undefined_constant(m: Ptr<CodeAssembler>) -> Ptr<Node> {
    m.load_root(RootIndex::UndefinedValue).to_node_ptr()
}

pub unsafe fn load_object_field(
    m: Ptr<CodeAssembler>,
    object: Ptr<Node>,
    offset: i32,
    type_: MachineType,
) -> Ptr<Node> {
    m.load_machine_type_with_offset(
        type_,
        object,
        m.int_ptr_constant(offset.wrapping_sub(HEAP_OBJECT_TAG) as isize).to_node_ptr(),
    )
}

pub unsafe fn load_map(m: Ptr<CodeAssembler>, object: Ptr<Node>) -> Ptr<Node> {
    load_object_field(m, object, JSObject::MAP_OFFSET, MachineType::AnyTagged())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleSmiReturnTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleSmiReturnTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleSmiReturnTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        m.return_(TNode::from_t_node_smi(smi_tag(m.p(), m.int_ptr_constant(37))));
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check_eq!(
            37,
            ft.call_checked::<Smi, Handle<Smi>>().deref_smi().value(),
            c"37 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleSmiReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 58), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleSmiReturnTest>(TestFactoryImpl::<CodeAssemblerTestSimpleSmiReturnTest>::new_code_assembler_test_simple_smi_return_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleSmiReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_SMI_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleSmiReturnTestVtable {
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
pub struct CodeAssemblerTestSimpleIntPtrReturnTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleIntPtrReturnTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleIntPtrReturnTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let mut test: i32 = 0;
        m.return_(m.bitcast_word_to_tagged(TNode::from_t_node_int_ptr_t(
            m.int_ptr_constant(test.p().raw() as usize as isize),
        )));
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        let result = MaybeDirectHandle::from_maybe_handle(ft.call());
        check_eq!(
            test.p().raw() as usize,
            result.to_handle_checked_2().deref_object().ptr(),
            c"reinterpret_cast<Address>(&test) == (*result.ToHandleChecked()).ptr()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_int_ptr_return_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleIntPtrReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 67)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 67), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 67), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleIntPtrReturnTest>(TestFactoryImpl::<CodeAssemblerTestSimpleIntPtrReturnTest>::new_code_assembler_test_simple_int_ptr_return_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleIntPtrReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_INT_PTR_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleIntPtrReturnTestVtable {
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
pub struct CodeAssemblerTestSimpleDoubleReturnTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleDoubleReturnTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleDoubleReturnTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        m.return_(TNode::from_t_node_number(m.number_constant(0.5)));
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check_eq!(
            0.5,
            ft.call_checked::<HeapNumber, Handle_2<HeapNumber>>().value(),
            c"0.5 == ft.CallChecked<HeapNumber>()->value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_double_return_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleDoubleReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 79), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleDoubleReturnTest>(TestFactoryImpl::<CodeAssemblerTestSimpleDoubleReturnTest>::new_code_assembler_test_simple_double_return_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleDoubleReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_DOUBLE_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleDoubleReturnTestVtable {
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
pub struct CodeAssemblerTestSimpleCallRuntime1ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleCallRuntime1ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleCallRuntime1ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let context = m.heap_constant_no_hole(Handle_2::<Context>::from_handle(isolate.native_context()));
        let b = smi_tag(m.p(), m.int_ptr_constant(0));
        m.return_(m.call_runtime_with_arg_2::<Object, _>(FunctionId::IsSmi, TNode::from_t_node_context(context), b));
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check!(
            ft.call_checked::<Boolean, Handle_2<Boolean>>().is_identical_to(isolate.factory().true_value()),
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_runtime1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleCallRuntime1Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 88), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleCallRuntime1ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleCallRuntime1ArgTest>::new_code_assembler_test_simple_call_runtime1_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleCallRuntime1ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME1_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleCallRuntime1ArgTestVtable {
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
pub struct CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleTailCallRuntime1ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let context = m.heap_constant_no_hole(Handle_2::<Context>::from_handle(isolate.native_context()));
        let b = smi_tag(m.p(), m.int_ptr_constant(0));
        m.tail_call_runtime_with_arg_2(FunctionId::IsSmi, TNode::from_t_node_context(context), b);
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check!(
            ft.call_checked::<Boolean, Handle_2<Boolean>>().is_identical_to(isolate.factory().true_value()),
            c"ft.CallChecked<Boolean>().is_identical_to( isolate->factory()->true_value())"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_tail_call_runtime1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleTailCallRuntime1Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 101), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleTailCallRuntime1ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleTailCallRuntime1ArgTest>::new_code_assembler_test_simple_tail_call_runtime1_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleTailCallRuntime1ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME1_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleTailCallRuntime1ArgTestVtable {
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
pub struct CodeAssemblerTestSimpleCallRuntime2ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleCallRuntime2ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleCallRuntime2ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let context = m.heap_constant_no_hole(Handle_2::<Context>::from_handle(isolate.native_context()));
        let a = smi_tag(m.p(), m.int_ptr_constant(2));
        let b = smi_tag(m.p(), m.int_ptr_constant(4));
        m.return_(m.call_runtime_with_2_args_2::<Object, _, _>(
            FunctionId::Add,
            TNode::from_t_node_context(context),
            a,
            b,
        ));
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check_eq!(
            6,
            ft.call_checked::<Smi, Handle<Smi>>().deref_smi().value(),
            c"6 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_runtime2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleCallRuntime2Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 114), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleCallRuntime2ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleCallRuntime2ArgTest>::new_code_assembler_test_simple_call_runtime2_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleCallRuntime2ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_CALL_RUNTIME2_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleCallRuntime2ArgTestVtable {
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
pub struct CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleTailCallRuntime2ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let context = m.heap_constant_no_hole(Handle_2::<Context>::from_handle(isolate.native_context()));
        let a = smi_tag(m.p(), m.int_ptr_constant(2));
        let b = smi_tag(m.p(), m.int_ptr_constant(4));
        m.tail_call_runtime_with_2_args_2(FunctionId::Add, TNode::from_t_node_context(context), a, b);
        rt::local!(
            ft = FunctionTester::construct_with_code(isolate, DirectHandle::from_handle(asm_tester.generate_code()), 0)
        );
        check_eq!(
            6,
            ft.call_checked::<Smi, Handle<Smi>>().deref_smi().value(),
            c"6 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_tail_call_runtime2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleTailCallRuntime2Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 127), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleTailCallRuntime2ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleTailCallRuntime2ArgTest>::new_code_assembler_test_simple_tail_call_runtime2_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleTailCallRuntime2ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_TAIL_CALL_RUNTIME2_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleTailCallRuntime2ArgTestVtable {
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

pub unsafe fn create_sum_all_arguments_function(ft: Ptr<FunctionTester>) -> Handle_2<JSFunction> {
    let source = c"(function() {\n  var sum = 0 + this;\n  for (var i = 0; i < arguments.length; i++) {\n    sum += arguments[i];\n  }\n  return sum;\n})".p();
    ft.new_function(source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleCallJSFunction0ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let num_params: i32 = 1;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let function = m.parameter::<JSFunction>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
        );
        let context = m.get_js_context_parameter();
        let receiver = smi_tag(m.p(), m.int_ptr_constant(42));
        let result = TNode::<Object>::from_t_node_js_any(m.call_js(
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::from_t_node_js_function(function),
            TNode::from_t_node_smi(receiver),
        ));
        m.return_(result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result = MaybeDirectHandle::from_maybe_handle(ft.call_with_arg1_js_function(sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), result.to_handle_checked_2().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function0_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleCallJSFunction0Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 156)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 156), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 156), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleCallJSFunction0ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleCallJSFunction0ArgTest>::new_code_assembler_test_simple_call_js_function0_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleCallJSFunction0ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION0_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction0ArgTestVtable {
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
pub struct CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleCallJSFunction1ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let num_params: i32 = 1;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let function = m.parameter::<JSFunction>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_602_VALUE.p() }),
        );
        let context = m.get_js_context_parameter();
        let receiver = smi_tag(m.p(), m.int_ptr_constant(42));
        let a = smi_tag(m.p(), m.int_ptr_constant(13));
        let result = TNode::<Object>::from_t_node_js_any(m.call_js_with_arg(
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::from_t_node_js_function(function),
            TNode::from_t_node_smi(receiver),
            a,
        ));
        m.return_(result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result = MaybeDirectHandle::from_maybe_handle(ft.call_with_arg1_js_function(sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(55), result.to_handle_checked_2().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(55) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function1_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleCallJSFunction1Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 178), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleCallJSFunction1ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleCallJSFunction1ArgTest>::new_code_assembler_test_simple_call_js_function1_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleCallJSFunction1ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION1_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction1ArgTestVtable {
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
pub struct CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSimpleCallJSFunction2ArgTest, base: TestWithNativeContext);

impl CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let num_params: i32 = 2;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let function = m.parameter::<JSFunction>(
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_43_VALUE.p() }),
        );
        let context = m.get_js_context_parameter();
        let receiver = smi_tag(m.p(), m.int_ptr_constant(42));
        let a = smi_tag(m.p(), m.int_ptr_constant(13));
        let b = smi_tag(m.p(), m.int_ptr_constant(153));
        let result = TNode::<Object>::from_t_node_js_any(m.call_js_with_2_args(
            Builtins::Call(ConvertReceiverMode::Any),
            context,
            TNode::from_t_node_js_function(function),
            TNode::from_t_node_smi(receiver),
            a,
            b,
        ));
        m.return_(result);
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        let sum = create_sum_all_arguments_function(ft);
        let result = MaybeDirectHandle::from_maybe_handle(ft.call_with_arg1_js_function(sum));
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(208), result.to_handle_checked_2().deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(208) == *result.ToHandleChecked()");
    }
}

pub static CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_simple_call_js_function2_arg_test_test_info() {
    *CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleCallJSFunction2Arg".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 201), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSimpleCallJSFunction2ArgTest>(TestFactoryImpl::<CodeAssemblerTestSimpleCallJSFunction2ArgTest>::new_code_assembler_test_simple_call_js_function2_arg_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSimpleCallJSFunction2ArgTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SIMPLE_CALL_JS_FUNCTION2_ARG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSimpleCallJSFunction2ArgTestVtable {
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
pub struct CodeAssemblerTestVariableMerge1Test {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestVariableMerge1Test, base: TestWithNativeContext);

impl CodeAssemblerTestVariableMerge1Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(m.p())
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let temp = m.int32_constant(0);
        var1.assign(temp);
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l1, l2, BranchHint::None);
        m.bind(l1);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        m.goto(merge);
        m.bind(l2);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        m.goto(merge);
        m.bind(merge);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge1_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableMerge1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 225), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestVariableMerge1Test>(TestFactoryImpl::<CodeAssemblerTestVariableMerge1Test>::new_code_assembler_test_variable_merge1_test())).0).release().cast())
    };
}

impl CodeAssemblerTestVariableMerge1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_VARIABLE_MERGE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestVariableMerge1TestVtable {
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
pub struct CodeAssemblerTestVariableMerge2Test {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestVariableMerge2Test, base: TestWithNativeContext);

impl CodeAssemblerTestVariableMerge2Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(m.p())
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let temp = m.int32_constant(0);
        var1.assign(temp);
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l1, l2, BranchHint::None);
        m.bind(l1);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        m.goto(merge);
        m.bind(l2);
        let temp2 = m.int32_constant(2);
        var1.assign(temp2);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        m.goto(merge);
        m.bind(merge);
        let _cmp = cmp_ne_impl_int32_t(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge2_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableMerge2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 244), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestVariableMerge2Test>(TestFactoryImpl::<CodeAssemblerTestVariableMerge2Test>::new_code_assembler_test_variable_merge2_test())).0).release().cast())
    };
}

impl CodeAssemblerTestVariableMerge2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_VARIABLE_MERGE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestVariableMerge2TestVtable {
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
pub struct CodeAssemblerTestVariableMerge3Test {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestVariableMerge3Test, base: TestWithNativeContext);

impl CodeAssemblerTestVariableMerge3Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(m.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var2 = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(m.p())
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let temp = m.int32_constant(0);
        var1.assign(temp);
        var2.assign(temp);
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l1, l2, BranchHint::None);
        m.bind(l1);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        m.goto(merge);
        m.bind(l2);
        let temp2 = m.int32_constant(2);
        var1.assign(temp2);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        m.goto(merge);
        m.bind(merge);
        let _cmp = cmp_ne_impl_int32_t(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp");
        let _cmp = cmp_ne_impl_int32_t(var1.value(), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() != temp2");
        let _cmp = cmp_eq_impl_t_node_t_node(var2.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var2.value() == temp");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge3_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableMerge3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 265)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 265), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 265), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestVariableMerge3Test>(TestFactoryImpl::<CodeAssemblerTestVariableMerge3Test>::new_code_assembler_test_variable_merge3_test())).0).release().cast())
    };
}

impl CodeAssemblerTestVariableMerge3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_VARIABLE_MERGE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestVariableMerge3TestVtable {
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
pub struct CodeAssemblerTestVariableMergeBindFirstTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestVariableMergeBindFirstTest, base: TestWithNativeContext);

impl CodeAssemblerTestVariableMergeBindFirstTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var1 = TypedCodeAssemblerVariable::<Int32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(m.p())
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            merge = CodeAssemblerLabel::construct_with_merged_variable(
                m.p(),
                var1.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(end = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let temp = m.int32_constant(0);
        var1.assign(temp);
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l1, l2, BranchHint::None);
        m.bind(l1);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp");
        m.goto(merge);
        m.bind(merge);
        check!(var1.value().to_node_ptr() != temp.to_node_ptr(), c"var1.value() != temp");
        rt::check!(!var1.value().to_node_ptr().is_null(), v8_fatal, c"(var1.value()) != nullptr");
        m.goto(end);
        m.bind(l2);
        let temp2 = m.int32_constant(2);
        var1.assign(temp2);
        let _cmp = cmp_eq_impl_t_node_t_node(var1.value(), temp2);
        rt::check!(_cmp, v8_fatal, c"var1.value() == temp2");
        m.goto(merge);
        m.bind(end);
        check!(var1.value().to_node_ptr() != temp.to_node_ptr(), c"var1.value() != temp");
        rt::check!(!var1.value().to_node_ptr().is_null(), v8_fatal, c"(var1.value()) != nullptr");
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge_bind_first_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableMergeBindFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 290)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 290), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 290), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestVariableMergeBindFirstTest>(TestFactoryImpl::<CodeAssemblerTestVariableMergeBindFirstTest>::new_code_assembler_test_variable_merge_bind_first_test())).0).release().cast())
    };
}

impl CodeAssemblerTestVariableMergeBindFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_VARIABLE_MERGE_BIND_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestVariableMergeBindFirstTestVtable {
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
pub struct CodeAssemblerTestVariableMergeSwitchTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestVariableMergeSwitchTest, base: TestWithNativeContext);

impl CodeAssemblerTestVariableMergeSwitchTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var1 = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(m.p())
        );
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(default_label = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let mut labels: [Ptr<CodeAssemblerLabel>; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        let temp1 = m.smi_constant_i32(0);
        var1.assign(temp1);
        m.switch_i32(m.int32_constant(2).to_node_ptr(), default_label, values.p().cast(), labels.p().cast(), 2);
        m.bind(l1);
        let _cmp = cmp_eq_impl_t_node_t_node(temp1, var1.value());
        rt::check!(_cmp, v8_fatal, c"temp1 == var1.value()");
        m.return_(TNode::from_t_node_smi(temp1));
        m.bind(l2);
        let _cmp = cmp_eq_impl_t_node_t_node(temp1, var1.value());
        rt::check!(_cmp, v8_fatal, c"temp1 == var1.value()");
        let temp2 = m.smi_constant_i32(7);
        var1.assign(temp2);
        m.goto(default_label);
        m.bind(default_label);
        let _cmp = matches!(var1.value().to_node_ptr().opcode(), IrOpcodeValue::Phi);
        rt::check!(_cmp, v8_fatal, c"IrOpcode::kPhi == (*var1.value()).opcode()");
        check_eq!(
            2,
            var1.value().to_node_ptr().op().value_input_count(),
            c"2 == (*var1.value()).op()->ValueInputCount()"
        );
        let _cmp = cmp_eq_impl_t_node_node(temp1, NodeProperties::get_value_input(var1.value().to_node_ptr(), 0));
        rt::check!(_cmp, v8_fatal, c"temp1 == NodeProperties::GetValueInput(var1.value(), 0)");
        let _cmp = cmp_eq_impl_t_node_node(temp2, NodeProperties::get_value_input(var1.value().to_node_ptr(), 1));
        rt::check!(_cmp, v8_fatal, c"temp2 == NodeProperties::GetValueInput(var1.value(), 1)");
        m.return_(TNode::from_t_node_smi(temp1));
    }
}

pub static CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_variable_merge_switch_test_test_info() {
    *CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VariableMergeSwitch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 316), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestVariableMergeSwitchTest>(TestFactoryImpl::<CodeAssemblerTestVariableMergeSwitchTest>::new_code_assembler_test_variable_merge_switch_test())).0).release().cast())
    };
}

impl CodeAssemblerTestVariableMergeSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_VARIABLE_MERGE_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestVariableMergeSwitchTestVtable {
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
pub struct CodeAssemblerTestSplitEdgeBranchMergeTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSplitEdgeBranchMergeTest, base: TestWithNativeContext);

impl CodeAssemblerTestSplitEdgeBranchMergeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(merge = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l1, merge, BranchHint::None);
        m.bind(l1);
        m.goto(merge);
        m.bind(merge);
        use_!(Use::new(Ptr::to(&mut asm_tester.generate_code())));
    }
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_split_edge_branch_merge_test_test_info() {
    *CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitEdgeBranchMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 343), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSplitEdgeBranchMergeTest>(TestFactoryImpl::<CodeAssemblerTestSplitEdgeBranchMergeTest>::new_code_assembler_test_split_edge_branch_merge_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSplitEdgeBranchMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SPLIT_EDGE_BRANCH_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSplitEdgeBranchMergeTestVtable {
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
pub struct CodeAssemblerTestSplitEdgeSwitchMergeTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestSplitEdgeSwitchMergeTest, base: TestWithNativeContext);

impl CodeAssemblerTestSplitEdgeSwitchMergeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(l1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(l3 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(default_label = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        let mut labels: [Ptr<CodeAssemblerLabel>; 2] = [l1, l2];
        let mut values: [i32; 2] = [1, 2];
        m.branch_integral_t(TNode::from_t_node_int32_t(m.int32_constant(1)), l3, l1, BranchHint::None);
        m.bind(l3);
        m.switch_i32(m.int32_constant(2).to_node_ptr(), default_label, values.p().cast(), labels.p().cast(), 2);
        m.bind(l1);
        m.goto(l2);
        m.bind(l2);
        m.goto(default_label);
        m.bind(default_label);
        use_!(Use::new(Ptr::to(&mut asm_tester.generate_code())));
    }
}

pub static CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_split_edge_switch_merge_test_test_info() {
    *CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitEdgeSwitchMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 355), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestSplitEdgeSwitchMergeTest>(TestFactoryImpl::<CodeAssemblerTestSplitEdgeSwitchMergeTest>::new_code_assembler_test_split_edge_switch_merge_test())).0).release().cast())
    };
}

impl CodeAssemblerTestSplitEdgeSwitchMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_SPLIT_EDGE_SWITCH_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestSplitEdgeSwitchMergeTestVtable {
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
pub struct CodeAssemblerTestTestToConstantTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestTestToConstantTest, base: TestWithNativeContext);

impl CodeAssemblerTestTestToConstantTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        let mut value32: i32 = 0;
        let mut value64: isize = 0;
        let a = m.int32_constant(5);
        check!(
            m.try_to_int32_constant(TNode::from_t_node_int32_t(a), value32.p()),
            c"m.TryToInt32Constant(a, &value32)"
        );
        check!(
            m.try_to_int64_constant(TNode::from_t_node_int32_t(a), value64.p()),
            c"m.TryToInt64Constant(a, &value64)"
        );
        let mut b = m.int64_constant(1 << 32);
        check!(
            !m.try_to_int32_constant(TNode::from_t_node_int64_t(b), value32.p()),
            c"!m.TryToInt32Constant(b, &value32)"
        );
        check!(
            m.try_to_int64_constant(TNode::from_t_node_int64_t(b), value64.p()),
            c"m.TryToInt64Constant(b, &value64)"
        );
        b = m.int64_constant(13);
        check!(
            m.try_to_int32_constant(TNode::from_t_node_int64_t(b), value32.p()),
            c"m.TryToInt32Constant(b, &value32)"
        );
        check!(
            m.try_to_int64_constant(TNode::from_t_node_int64_t(b), value64.p()),
            c"m.TryToInt64Constant(b, &value64)"
        );
        let c = m.word32_shl(m.int32_constant(13), m.int32_constant(14));
        check!(
            !m.try_to_int32_constant(TNode::from_t_node_int32_t(c), value32.p()),
            c"!m.TryToInt32Constant(c, &value32)"
        );
        check!(
            !m.try_to_int64_constant(TNode::from_t_node_int32_t(c), value64.p()),
            c"!m.TryToInt64Constant(c, &value64)"
        );
        let d = m.reinterpret_cast::<IntPtrT>(undefined_constant(m.p()));
        check!(
            !m.try_to_int32_constant(TNode::from_t_node_int_ptr_t(d), value32.p()),
            c"!m.TryToInt32Constant(d, &value32)"
        );
        check!(
            !m.try_to_int64_constant(TNode::from_t_node_int_ptr_t(d), value64.p()),
            c"!m.TryToInt64Constant(d, &value64)"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_to_constant_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestToConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 373)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 373), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 373), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestTestToConstantTest>(TestFactoryImpl::<CodeAssemblerTestTestToConstantTest>::new_code_assembler_test_test_to_constant_test())).0).release().cast())
    };
}

impl CodeAssemblerTestTestToConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_TEST_TO_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestTestToConstantTestVtable {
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
pub struct CodeAssemblerTestDeferredCodePhiHintsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestDeferredCodePhiHintsTest, base: TestWithNativeContext);

impl CodeAssemblerTestDeferredCodePhiHintsTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(block1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::Deferred));
        m.goto(block1);
        m.bind(block1);
        {
            rt::object!(
                TypedCodeAssemblerVariable<Map>,
                var_object =
                    TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(m.p())
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    m.p(),
                    var_object.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            var_object.assign(
                Ptr::to(
                    &mut m.cast(load_map(m.p(), m.smi_constant_i32(0).to_node_ptr()), Ptr::new(rt::EMPTY.as_ptr())),
                )
                .to_t_node::<Map>(),
            );
            m.goto(loop_);
            m.bind(loop_);
            let map =
                Ptr::to(&mut m.cast(load_map(m.p(), var_object.value().to_node_ptr()), Ptr::new(rt::EMPTY.as_ptr())))
                    .to_t_node::<Map>();
            var_object.assign(map);
            m.goto(loop_);
        }
        check!(!asm_tester.generate_code().base.is_null(), c"!asm_tester.GenerateCode().is_null()");
    }
}

pub static CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_deferred_code_phi_hints_test_test_info() {
    *CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeferredCodePhiHints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 400)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 400), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 400), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestDeferredCodePhiHintsTest>(TestFactoryImpl::<CodeAssemblerTestDeferredCodePhiHintsTest>::new_code_assembler_test_deferred_code_phi_hints_test())).0).release().cast())
    };
}

impl CodeAssemblerTestDeferredCodePhiHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_DEFERRED_CODE_PHI_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestDeferredCodePhiHintsTestVtable {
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
pub struct CodeAssemblerTestTestOutOfScopeVariableTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestTestOutOfScopeVariableTest, base: TestWithNativeContext);

impl CodeAssemblerTestTestOutOfScopeVariableTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(block1 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(block2 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(block3 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(block4 = CodeAssemblerLabel::construct(m.p(), CodeAssemblerLabelType::NonDeferred));
        m.branch_integral_t(
            TNode::from_t_node(m.word_equal(
                TNode::from_t_node_int_ptr_t(
                    m.bitcast_tagged_to_word_for_tag_and_smi_bits(m.unchecked_parameter::<UnionHeapObject>(0)),
                ),
                TNode::from_t_node_int_ptr_t(m.int_ptr_constant(0)),
            )),
            block1,
            block4,
            BranchHint::None,
        );
        m.bind(block4);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_object = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(m.p())
            );
            m.branch_integral_t(
                TNode::from_t_node(m.word_equal(
                    TNode::from_t_node_int_ptr_t(
                        m.bitcast_tagged_to_word_for_tag_and_smi_bits(m.unchecked_parameter::<UnionHeapObject>(0)),
                    ),
                    TNode::from_t_node_int_ptr_t(m.int_ptr_constant(0)),
                )),
                block2,
                block3,
                BranchHint::None,
            );
            m.bind(block2);
            var_object.assign(m.int_ptr_constant(55));
            m.goto(block1);
            m.bind(block3);
            var_object.assign(m.int_ptr_constant(66));
            m.goto(block1);
        }
        m.bind(block1);
        check!(!asm_tester.generate_code().base.is_null(), c"!asm_tester.GenerateCode().is_null()");
    }
}

pub static CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_out_of_scope_variable_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestOutOfScopeVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 422), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestTestOutOfScopeVariableTest>(TestFactoryImpl::<CodeAssemblerTestTestOutOfScopeVariableTest>::new_code_assembler_test_test_out_of_scope_variable_test())).0).release().cast())
    };
}

impl CodeAssemblerTestTestOutOfScopeVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_TEST_OUT_OF_SCOPE_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestTestOutOfScopeVariableTestVtable {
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
pub struct CodeAssemblerTestExceptionHandlerTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestExceptionHandlerTest, base: TestWithNativeContext);

impl CodeAssemblerTestExceptionHandlerTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let num_params: i32 = 0;
        rt::object!(
            asm_tester = CodeAssemblerTester::construct_with_parameter_count(
                isolate,
                js_parameter_count(num_params),
                c"test".p()
            )
        );
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(TNode::<Object>::from_t_node_smi(m.smi_constant_i32(0)), m.p())
        );
        rt::object!(
            exception = CodeAssemblerLabel::construct_with_vars(
                m.p(),
                initializer_list::of(&[var.cast()]),
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(handler = ScopedExceptionHandler::construct_code_assembler_label(m.p(), exception, var));
            let context = m.heap_constant_no_hole(Handle_2::<Context>::from_handle(isolate.native_context()));
            m.call_runtime_with_arg_2::<Object, _>(
                FunctionId::Throw,
                TNode::from_t_node_context(context),
                m.smi_constant_i32(2),
            );
        }
        m.return_(TNode::from_t_node_smi(m.smi_constant_i32(1)));
        m.bind(exception);
        m.return_(var.value());
        rt::local!(
            ft = FunctionTester::construct_with_code(
                isolate,
                DirectHandle::from_handle(asm_tester.generate_code()),
                num_params
            )
        );
        check_eq!(
            2,
            ft.call_checked::<Smi, Handle<Smi>>().deref_smi().value(),
            c"2 == (*ft.CallChecked<Smi>()).value()"
        );
    }
}

pub static CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_exception_handler_test_test_info() {
    *CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExceptionHandler".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 454)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 454), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestExceptionHandlerTest>(TestFactoryImpl::<CodeAssemblerTestExceptionHandlerTest>::new_code_assembler_test_exception_handler_test())).0).release().cast())
    };
}

impl CodeAssemblerTestExceptionHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_EXCEPTION_HANDLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestExceptionHandlerTestVtable {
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
pub struct CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestTestCodeAssemblerCodeCommentTest, base: TestWithNativeContext);

impl CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    pub unsafe fn test_body(&self) {}
}

pub static CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_test_code_assembler_code_comment_test_test_info() {
    *CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCodeAssemblerCodeComment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 477)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 477), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 477), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestTestCodeAssemblerCodeCommentTest>(TestFactoryImpl::<CodeAssemblerTestTestCodeAssemblerCodeCommentTest>::new_code_assembler_test_test_code_assembler_code_comment_test())).0).release().cast())
    };
}

impl CodeAssemblerTestTestCodeAssemblerCodeCommentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_TEST_CODE_ASSEMBLER_CODE_COMMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestTestCodeAssemblerCodeCommentTestVtable {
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
pub struct CodeAssemblerTestStaticAssertTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestStaticAssertTest, base: TestWithNativeContext);

impl CodeAssemblerTestStaticAssertTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
        rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
        m.static_assert(m.reinterpret_cast::<BoolT>(m.int32_constant(1).to_node_ptr()), c"unknown position".p());
        use_!(Use::new(Ptr::to(&mut asm_tester.generate_code())));
    }
}

pub static CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_static_assert_test_test_info() {
    *CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StaticAssert".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/code-assembler-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    503,
                ))
                .0,
            ),
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".p(),
                503,
            ),
            SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/code-assembler-unittest.cc".p(),
                503,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestStaticAssertTest>(
                    TestFactoryImpl::<CodeAssemblerTestStaticAssertTest>::new_code_assembler_test_static_assert_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CodeAssemblerTestStaticAssertTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_STATIC_ASSERT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestStaticAssertTestVtable {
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
pub struct CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    pub base: TestWithNativeContext,
}

rt::derives!(CodeAssemblerTestClearStaleDispatchHandleEntryTest, base: TestWithNativeContext);

impl CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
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
                        c"test".p()
                    )
                );
                rt::scoped!(CodeAssembler, m = CodeAssembler::new(asm_tester.state()));
                m.return_(TNode::from_t_node_smi(smi_tag(m.p(), m.int_ptr_constant(42))));
                <DirectHandle<Code>>::from_handle(asm_tester.generate_code_close_and_escape())
            };
            let source = c"(function (a) {})".p();
            let function: Handle_2<JSFunction> = {
                rt::local!(t = FunctionTester::construct(isolate, source, 0));
                t.function
            };
            old_code = direct_handle_tagged::<Code, _, Handle_2<Code>>(
                function.code(IsolateForSandbox::from_isolate(isolate)),
                isolate,
            );
            function.update_code(isolate, new_code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            old_code = inner.close_and_escape_direct_handle::<_, _, Tagged<Code>>(old_code);
            // The function has been updated with new code. The entry in the dispatch
            // handle table now points to the new code. However, both the function and
            // the new code object are not reachable after this scope closes and will
            // be reclaimed by the GC. On the other hand, the old code escapes and
            // will not be reclaimed.
        }
        // The GC should correctly clear the stale dispatch table entry.
        isolate.heap_mut().collect_garbage(
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

pub static CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_assembler_test_clear_stale_dispatch_handle_entry_test_test_info() {
    *CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClearStaleDispatchHandleEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 511)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 511), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/code-assembler-unittest.cc".p(), 511), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeAssemblerTestClearStaleDispatchHandleEntryTest>(TestFactoryImpl::<CodeAssemblerTestClearStaleDispatchHandleEntryTest>::new_code_assembler_test_clear_stale_dispatch_handle_entry_test())).0).release().cast())
    };
}

impl CodeAssemblerTestClearStaleDispatchHandleEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_ASSEMBLER_TEST_CLEAR_STALE_DISPATCH_HANDLE_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeAssemblerTestClearStaleDispatchHandleEntryTestVtable {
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
