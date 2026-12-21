// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::src::base::logging::v8_fatal;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::interface_descriptors::{JSTrampolineDescriptor, JSTrampolineDescriptorParameterIndices};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode, WordT};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, is_js_any, is_object};
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsSmi, cast};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
use crate::test_::cctest::cctest_utils::get_stack_pointer;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{SOURCE_LOCATION_IMPL_145_VALUE, SOURCE_LOCATION_IMPL_148_VALUE};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestNameDictionaryLookupResult {
    Found,
    NotFound,
}

pub unsafe fn make_constant_node_object(m: Ptr<CodeStubAssembler>, value: Handle<Object>) -> TNode<Object> {
    if is_object::<CastTraitsImpl<Smi>, CastTraitsSmi>(value) {
        return TNode::from_t_node_smi(m.smi_constant_i32(Smi::to_int(value.deref_object())));
    }
    TNode::from_t_node_heap_object(m.heap_constant_no_hole_heap_object(cast::<HeapObject, Object, _, _>(value)))
}

pub unsafe fn make_constant_node_smi(m: Ptr<CodeStubAssembler>, value: Handle<Smi>) -> TNode<Smi> {
    m.smi_constant_i32(Smi::to_int(TaggedObject::from_tagged_impl(value.deref_smi().base)))
}

pub unsafe fn make_constant_node_js_any(m: Ptr<CodeStubAssembler>, value: Handle<JSAny>) -> TNode<JSAny> {
    if is_js_any::<Smi, CastTraitsSmi>(value) {
        return TNode::from_t_node_smi(m.smi_constant_i32(Smi::to_int(value.deref().base)));
    }
    TNode::from_t_node_js_any_not_smi(m.heap_constant_no_hole::<JSAnyNotSmi, Handle<JSAnyNotSmi>>(cast::<
        JSAnyNotSmi,
        JSAny,
        _,
        Handle<JSAnyNotSmi>,
    >(value)))
}

/// Builds a CSA function that calls |target| function with given arguments
/// |number_of_iterations| times and checks that the stack pointer values before
/// the calls and after the calls are the same.
/// Then this new function is called multiple times.
pub unsafe fn call_function_with_stack_pointer_checks(
    isolate: Ptr<Isolate>,
    mut expected_result: Handle<Object>,
    mut target: Handle<JSAny>,
    mut receiver: Handle<JSAny>,
    mut args: Handle<Smi>,
    mut args_2: Handle<Smi>,
    mut args_3: Handle<Smi>,
    mut args_4: Handle<Smi>,
) {
    // Setup CSA for creating TFJ-style builtin.
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_descriptor(
            isolate,
            Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base),
            c"test".p()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(asm_tester.state()));
        let mut context = m.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_145_VALUE.p() }),
        );
        // get_stack_pointer is available only when V8_CC_GNU is defined.
        let get_stack_ptr = m.external_constant(ExternalReference::create_usize(
            rt::fn_address(get_stack_pointer as unsafe fn() -> usize),
            ExternalReferenceType::BUILTIN_CALL,
        ));
        // CSA doesn't have instructions for reading current stack pointer value,
        // so we use a C function that returns address of its local variable.
        // This is a good-enough approximation for the stack pointer.
        let type_intptr = MachineType::IntPtr();
        let stack_pointer0 = m.unchecked_cast::<WordT>(
            m.call_c_function(get_stack_ptr.to_node_ptr(), optional_3::from_value_2(type_intptr)),
        );
        // CSA::call_c_function() aligns stack pointer before the call, so off-by one
        // errors will not be detected. In order to handle this we do the calls in a
        // loop in order to exaggerate the effect of potentially broken stack
        // pointer so that the get_stack_pointer function will be able to notice it.
        {
            let a = m.int_ptr_constant(0);
            let a_2 = m.int_ptr_constant(153);
            rt::object!(
                function<*const __policy_storage, *mut TNode<IntPtrT>>,
                t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                    CallFunctionWithStackPointerChecksClosure,
                >(CallFunctionWithStackPointerChecksClosure {
                    m,
                    context: context.p(),
                    target: target.p(),
                    receiver: receiver.p(),
                    args_4: args.p(),
                    args_5: args_2.p(),
                    args_6: args_3.p(),
                    args_7: args_4.p(),
                    expected_result: expected_result.p()
                })
            );
            m.build_fast_loop(a, a_2, t, 1, CodeStubAssembler::NO_LOOP_UNROLLING, IndexAdvanceMode::Post);
        }
        let stack_pointer1 = m.unchecked_cast::<WordT>(
            m.call_c_function(get_stack_ptr.to_node_ptr(), optional_3::from_value_2(type_intptr)),
        );
        m.fast_check(m.word_equal(stack_pointer0, stack_pointer1));
        m.return_(TNode::from_t_node_smi(m.smi_constant_i32(42)));
    }
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 1));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    for _ in 0..100i32 {
        result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), result.deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == *result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionWithStackPointerChecksClosure {
    pub m: Ptr<CodeStubAssembler>,
    pub context: Ptr<TNode<Context>>,
    pub target: Ptr<Handle<JSAny>>,
    pub receiver: Ptr<Handle<JSAny>>,
    pub args_4: Ptr<Handle<Smi>>,
    pub args_5: Ptr<Handle<Smi>>,
    pub args_6: Ptr<Handle<Smi>>,
    pub args_7: Ptr<Handle<Smi>>,
    pub expected_result: Ptr<Handle<Object>>,
}

impl CallFunctionWithStackPointerChecksClosure {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        let result = TNode::<Object>::from_t_node_js_any(self.m.call_js_any_with_4_args(
            *self.context,
            make_constant_node_js_any(self.m, *self.target),
            make_constant_node_js_any(self.m, *self.receiver),
            make_constant_node_smi(self.m, *self.args_4),
            make_constant_node_smi(self.m, *self.args_5),
            make_constant_node_smi(self.m, *self.args_6),
            make_constant_node_smi(self.m, *self.args_7),
        ));
        self.m.fast_check(self.m.tagged_equal(
            TNode::from_t_node_object(result),
            TNode::from_t_node_object(make_constant_node_object(self.m, *self.expected_result)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_148_VALUE.p() }),
        ));
    }
}
