// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-code-stub-assembler.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::src::base::logging::v8_fatal;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::interface_descriptors::{JSTrampolineDescriptor, JSTrampolineDescriptorParameterIndices};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode, WordT};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, is_js_any, is_object};
use crate::src::objects::casting::{CastTraitsSmi, cast};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, UnionHeapObject};
use crate::test_::cctest::cctest_utils::get_stack_pointer;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{SOURCE_LOCATION_IMPL_118_VALUE, SOURCE_LOCATION_IMPL_13_VALUE};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestNameDictionaryLookupResult {
    Found,
    NotFound,
}

pub unsafe fn make_constant_node_object(m: *mut CodeStubAssembler, value: Handle<Object>) -> TNode<Object> {
    if is_object::<Smi>(value) {
        return TNode::from_t_node_smi(CodeAssembler::smi_constant_i32(
            m as *mut CodeAssembler,
            Smi::to_int(value.deref_object()),
        ));
    }
    TNode::from_t_node_heap_object(CodeAssembler::heap_constant_no_hole_heap_object(
        m as *mut CodeAssembler,
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(value),
    ))
}

pub unsafe fn make_constant_node_smi(m: *mut CodeStubAssembler, value: Handle<Smi>) -> TNode<Smi> {
    CodeAssembler::smi_constant_i32(
        m as *mut CodeAssembler,
        Smi::to_int(TaggedObject::from_tagged_impl(value.deref_smi().base)),
    )
}

pub unsafe fn make_constant_node_js_any(m: *mut CodeStubAssembler, value: Handle<JSAny>) -> TNode<JSAny> {
    if is_js_any::<Smi, CastTraitsSmi>(value) {
        return TNode::from_t_node_smi(CodeAssembler::smi_constant_i32(
            m as *mut CodeAssembler,
            Smi::to_int(value.deref_2().base),
        ));
    }
    TNode::from_t_node_js_any_not_smi(CodeAssembler::heap_constant_no_hole::<JSAnyNotSmi>(
        m as *mut CodeAssembler,
        cast::<Handle<JSAny>, Handle<JSAnyNotSmi>, JSAnyNotSmi, JSAny>(value),
    ))
}

/// Builds a CSA function that calls |target| function with given arguments
/// |number_of_iterations| times and checks that the stack pointer values before
/// the calls and after the calls are the same.
/// Then this new function is called multiple times.
pub unsafe fn call_function_with_stack_pointer_checks(
    isolate: *mut Isolate,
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
            &JSTrampolineDescriptor::new().base.base.base,
            c"test".as_ptr()
        )
    );
    {
        rt::object!(m = CodeStubAssembler::construct(CodeAssemblerTester::state(asm_tester)));
        let mut context = CodeAssembler::parameter_context(
            m as *mut CodeAssembler,
            JSTrampolineDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_13_VALUE.p() }),
        );
        // get_stack_pointer is available only when V8_CC_GNU is defined.
        let get_stack_ptr = CodeAssembler::external_constant(
            m as *mut CodeAssembler,
            ExternalReference::create_usize(
                rt::fn_address(get_stack_pointer as unsafe fn() -> usize),
                ExternalReferenceType::BUILTIN_CALL,
            ),
        );
        // CSA doesn't have instructions for reading current stack pointer value,
        // so we use a C function that returns address of its local variable.
        // This is a good-enough approximation for the stack pointer.
        let type_intptr = MachineType::IntPtr();
        let stack_pointer0 = CodeAssembler::unchecked_cast::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::call_c_function_2(
                m as *mut CodeAssembler,
                get_stack_ptr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_intptr),
            ),
        );
        // CSA::call_c_function() aligns stack pointer before the call, so off-by one
        // errors will not be detected. In order to handle this we do the calls in a
        // loop in order to exaggerate the effect of potentially broken stack
        // pointer so that the get_stack_pointer function will be able to notice it.
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            CodeStubAssembler::build_fast_loop(
                m,
                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 0),
                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 153),
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        CallFunctionWithStackPointerChecksClosure,
                    >(
                        t.p(),
                        CallFunctionWithStackPointerChecksClosure {
                            m,
                            context: &raw mut context,
                            target: &raw mut target,
                            receiver: &raw mut receiver,
                            args_4: &raw mut args,
                            args_5: &raw mut args_2,
                            args_6: &raw mut args_3,
                            args_7: &raw mut args_4,
                            expected_result: &raw mut expected_result,
                        },
                    );
                    t.live()
                },
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        let stack_pointer1 = CodeAssembler::unchecked_cast::<WordT>(
            m as *mut CodeAssembler,
            CodeAssembler::call_c_function_2(
                m as *mut CodeAssembler,
                get_stack_ptr.to_node_ptr(),
                optional::<MachineType>::from_v_ref(type_intptr),
            ),
        );
        CodeStubAssembler::fast_check(
            m,
            CodeAssembler::word_equal(m as *mut CodeAssembler, stack_pointer0, stack_pointer1),
        );
        CodeAssembler::return_(
            m as *mut CodeAssembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(m as *mut CodeAssembler, 42)),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            1
        )
    );
    let mut result = DirectHandle::<Object>::new();
    for _ in 0..100i32 {
        result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), result.deref_object());
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == *result");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionWithStackPointerChecksClosure {
    pub m: *mut CodeStubAssembler,
    pub context: *mut TNode<Context>,
    pub target: *mut Handle<JSAny>,
    pub receiver: *mut Handle<JSAny>,
    pub args_4: *mut Handle<Smi>,
    pub args_5: *mut Handle<Smi>,
    pub args_6: *mut Handle<Smi>,
    pub args_7: *mut Handle<Smi>,
    pub expected_result: *mut Handle<Object>,
}

impl CallFunctionWithStackPointerChecksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let result = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_t_node_js_any::<Smi>(
            (*this).m,
            *(*this).context,
            make_constant_node_js_any((*this).m, *(*this).target),
            make_constant_node_js_any((*this).m, *(*this).receiver),
            make_constant_node_smi((*this).m, *(*this).args_4),
            make_constant_node_smi((*this).m, *(*this).args_5),
            make_constant_node_smi((*this).m, *(*this).args_6),
            make_constant_node_smi((*this).m, *(*this).args_7),
        ));
        CodeStubAssembler::fast_check(
            (*this).m,
            CodeStubAssembler::tagged_equal(
                (*this).m,
                TNode::<UnionHeapObject>::from_t_node_object(result),
                TNode::<UnionHeapObject>::from_t_node_object(make_constant_node_object(
                    (*this).m,
                    *(*this).expected_result,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_118_VALUE.p() }),
            ),
        );
    }
}
