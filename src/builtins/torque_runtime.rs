// From src/builtins/torque-runtime.cc, src/builtins/torque-runtime.h

use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins, ExampleBuiltinForTorqueFunctionPointerType};
use crate::src::builtins::copies::lib::__functional::function::{__Cr_function_fn_2a477, __Cr_function_fn_a1118};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    make_unique_Block_5ed7, make_unique_Handler_Function_ptr_ref_Type_0, make_unique_f535,
};
use crate::src::builtins::copies::lib::__optional::optional::optional_CodeStubArguments;
use crate::src::builtins::copies::lib::__vector::vector::{
    vector_unique_ptr_Block, vector_unique_ptr_CodeAssemblerLabel, vector_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_pair_TNode_Object_const_i8_ptr;
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_frame_arguments_argc_type,
};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSDispatchHandleT,
    TNode_Object, TNode_Smi, TNode_Uint32T, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::branch_hint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel, CodeAssemblerLabel_Type,
    CodeAssemblerParameterizedLabelBase, CodeAssemblerState, CodeAssemblerVariable,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_MachineRepresentation, vector_pair_const_i8_ptr_i32,
};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::runtime::runtime::Runtime_FunctionId;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: CodeAssemblerParameterizedLabelBase,
}

impl Block {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: usize, p3: CodeAssemblerLabel_Type) {
        CodeAssemblerParameterizedLabelBase::ctor(this as *mut CodeAssemblerParameterizedLabelBase, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerParameterizedLabelBase::dtor(this as *mut CodeAssemblerParameterizedLabelBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handler {
    pub base: CodeAssemblerExceptionHandlerLabel,
}

impl Handler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabel_Type) {
        CodeAssemblerExceptionHandlerLabel::ctor(this as *mut CodeAssemblerExceptionHandlerLabel, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerExceptionHandlerLabel::dtor(this as *mut CodeAssemblerExceptionHandlerLabel);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub base: CodeStubAssembler,
    pub blocks: vector_unique_ptr_Block,
    pub labels: vector_unique_ptr_CodeAssemblerLabel,
    pub handlers: vector_unique_ptr_Handler,
    pub arguments: optional_CodeStubArguments,
    pub is_macro_: bool,
}

impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, is_macro: bool) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        (*this).blocks = vector_unique_ptr_Block::new();
        (*this).labels = vector_unique_ptr_CodeAssemblerLabel::new();
        (*this).handlers = vector_unique_ptr_Handler::new();
        (*this).arguments = optional_CodeStubArguments::new();
        (*this).is_macro_ = is_macro;
        if (*this).is_macro_ {
            CodeAssembler::PushSourcePosition(this as *mut CodeAssembler);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).is_macro_ {
            CodeAssembler::PopSourcePosition(this as *mut CodeAssembler);
        }
        vector_unique_ptr_Handler::dtor(&raw mut (*this).handlers);
        vector_unique_ptr_CodeAssemblerLabel::dtor(&raw mut (*this).labels);
        vector_unique_ptr_Block::dtor(&raw mut (*this).blocks);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    // CodeAssembler and its parts let only this class do these.
    #[inline]
    pub unsafe fn raw_assembler(this: *mut Self) -> *mut RawMachineAssembler {
        CodeAssembler::raw_assembler(this as *const CodeAssembler)
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, index: i32, pair: *mut Node) -> *mut Node {
        CodeAssembler::Projection(this as *mut CodeAssembler, index, pair)
    }

    #[inline]
    pub unsafe fn PushHandler(this: *mut Self, handler: *mut Handler) {
        CodeAssemblerState::PushExceptionHandler(
            CodeAssembler::state(this as *mut CodeAssembler),
            handler as *mut CodeAssemblerExceptionHandlerLabel,
        );
    }

    #[inline]
    pub unsafe fn PopHandler(this: *mut Self) {
        CodeAssemblerState::PopExceptionHandler(CodeAssembler::state(this as *mut CodeAssembler));
    }

    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, representation: MachineRepresentation) -> *mut CodeAssemblerVariable {
        let p_1 = rt::operator_new(size_of::<CodeAssemblerVariable>()) as *mut CodeAssemblerVariable;
        CodeAssemblerVariable::ctor(p_1, this as *mut CodeAssembler, representation);
        p_1
    }

    #[inline]
    pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) {
        if !variable.is_null() {
            CodeAssemblerVariable::dtor(variable);
            rt::operator_delete(variable as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) {
        CodeAssemblerVariable::Bind(variable, value);
    }

    #[inline]
    pub unsafe fn JSParameterCount(this: *mut Self) -> i32 {
        CallDescriptor::JSParameterCount(RawMachineAssembler::call_descriptor(Self::raw_assembler(this))) as i32
    }

    #[inline]
    pub unsafe fn UntypedParameter(this: *mut Self, index: i32) -> *mut Node {
        CodeAssembler::UncheckedParameter_Object(this as *mut CodeAssembler, index).to_Node_ptr()
    }
}

pub unsafe fn As_BoolT(node: *mut Node) -> TNode_BoolT { TNode_BoolT::UncheckedCast(node) }

pub unsafe fn As_Int32T(node: *mut Node) -> TNode_Int32T { TNode_Int32T::UncheckedCast(node) }

pub unsafe fn As_IntPtrT(node: *mut Node) -> TNode_IntPtrT { TNode_IntPtrT::UncheckedCast(node) }

pub unsafe fn As_JSDispatchHandleT(node: *mut Node) -> TNode_JSDispatchHandleT {
    TNode_JSDispatchHandleT::UncheckedCast(node)
}

pub unsafe fn As_Object(node: *mut Node) -> TNode_Object { TNode_Object::UncheckedCast(node) }

pub unsafe fn As_Smi(node: *mut Node) -> TNode_Smi { TNode_Smi::UncheckedCast(node) }

pub unsafe fn As_Uint32T(node: *mut Node) -> TNode_Uint32T { TNode_Uint32T::UncheckedCast(node) }

pub unsafe fn As_UintPtrT(node: *mut Node) -> TNode_UintPtrT { TNode_UintPtrT::UncheckedCast(node) }

pub unsafe fn As_JSAny(node: *mut Node) -> TNode_JSAny { TNode_JSAny::UncheckedCast(node) }

pub unsafe fn As_84bb(node: *mut Node) -> TNode_0ae0 { TNode_0ae0::UncheckedCast(node) }

pub unsafe fn As_Word32T(node: *mut Node) -> TNode_Word32T { TNode_Word32T::UncheckedCast(node) }

pub unsafe fn As_WordT(node: *mut Node) -> TNode_WordT { TNode_WordT::UncheckedCast(node) }

pub unsafe fn FromRust(representation: u8) -> MachineRepresentation {
    // The order of Rust's `Rep`.
    *(FromRust_kRepresentations.p() as *const MachineRepresentation).offset(representation as isize)
}

// The order of Rust's `Rep`.
pub static FromRust_kRepresentations: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    machine_representation::kWord32,
    machine_representation::kWord64,
    machine_representation::kTaggedSigned,
    machine_representation::kTaggedPointer,
    machine_representation::kTagged,
    machine_representation::kFloat32,
    machine_representation::kFloat64,
    machine_representation::kSimd128,
]);

pub unsafe fn ToVector(ret: *mut __Cr_vector_Node_ptr_6063a, nodes: *const *mut Node, count: usize) {
    __Cr_vector_Node_ptr_6063a::ctor_const_Node_ptr_ptr_0(ret, nodes, nodes.add(count));
}

// Calls `f` with the context and the other arguments, each on its own, as
// CodeAssembler's templates have them.
pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_c2c8c(
    nodes: *const *mut Node,
    count: usize,
    f: CallBuiltin_Lambda,
) -> *mut Node {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_7b60e { nodes };
    match count.wrapping_sub(1) {
        0 => return CallBuiltin_Lambda::call_TNode_Object(&raw const f, context),
        1 => {
            return CallBuiltin_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
            );
        }
        2 => {
            return CallBuiltin_Lambda::call_TNode_Object_a563(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
            );
        }
        3 => {
            return CallBuiltin_Lambda::call_TNode_Object_f3fb(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
            );
        }
        4 => {
            return CallBuiltin_Lambda::call_TNode_Object_c6fc(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
            );
        }
        5 => {
            return CallBuiltin_Lambda::call_TNode_Object_0b74(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
            );
        }
        6 => {
            return CallBuiltin_Lambda::call_TNode_Object_1791(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 6),
            );
        }
        7 => {
            return CallBuiltin_Lambda::call_TNode_Object_0cf5(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 7),
            );
        }
        8 => {
            return CallBuiltin_Lambda::call_TNode_Object_0519(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 8),
            );
        }
        9 => {
            return CallBuiltin_Lambda::call_TNode_Object_fb25(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 9),
            );
        }
        10 => {
            return CallBuiltin_Lambda::call_TNode_Object_2f2f(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_7b60e::call(&raw const n, 10),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_86370(
    nodes: *const *mut Node,
    count: usize,
    f: CallBuiltinVoid_Lambda,
) {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_31655 { nodes };
    match count.wrapping_sub(1) {
        0 => {
            CallBuiltinVoid_Lambda::call_TNode_Object(&raw const f, context);
            return;
        }
        1 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
            );
            return;
        }
        2 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_09cc(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
            );
            return;
        }
        3 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_ad9b(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
            );
            return;
        }
        4 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_e3c8(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
            );
            return;
        }
        5 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_609f(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
            );
            return;
        }
        6 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_8647(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 6),
            );
            return;
        }
        7 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_cb03(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 7),
            );
            return;
        }
        8 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_951a(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 8),
            );
            return;
        }
        9 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_fe80(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 9),
            );
            return;
        }
        10 => {
            CallBuiltinVoid_Lambda::call_TNode_Object_e1ea(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_31655::call(&raw const n, 10),
            );
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_18127(
    nodes: *const *mut Node,
    count: usize,
    f: TailCallBuiltin_Lambda,
) {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_15b13 { nodes };
    match count.wrapping_sub(1) {
        0 => {
            TailCallBuiltin_Lambda::call_TNode_Object(&raw const f, context);
            return;
        }
        1 => {
            TailCallBuiltin_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
            );
            return;
        }
        2 => {
            TailCallBuiltin_Lambda::call_TNode_Object_7c7a(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
            );
            return;
        }
        3 => {
            TailCallBuiltin_Lambda::call_TNode_Object_b3b8(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
            );
            return;
        }
        4 => {
            TailCallBuiltin_Lambda::call_TNode_Object_2c2f(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
            );
            return;
        }
        5 => {
            TailCallBuiltin_Lambda::call_TNode_Object_8006(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
            );
            return;
        }
        6 => {
            TailCallBuiltin_Lambda::call_TNode_Object_91c1(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 6),
            );
            return;
        }
        7 => {
            TailCallBuiltin_Lambda::call_TNode_Object_b4c0(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 7),
            );
            return;
        }
        8 => {
            TailCallBuiltin_Lambda::call_TNode_Object_6b22(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 8),
            );
            return;
        }
        9 => {
            TailCallBuiltin_Lambda::call_TNode_Object_b861(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 9),
            );
            return;
        }
        10 => {
            TailCallBuiltin_Lambda::call_TNode_Object_631e(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_15b13::call(&raw const n, 10),
            );
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_e50a3(
    nodes: *const *mut Node,
    count: usize,
    f: CallBuiltinPointer_Lambda,
) -> *mut Node {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_a411d { nodes };
    match count.wrapping_sub(1) {
        0 => return CallBuiltinPointer_Lambda::call_TNode_Object(&raw const f, context),
        1 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
            );
        }
        2 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_ce2f(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
            );
        }
        3 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_3f7e(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
            );
        }
        4 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_1918(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
            );
        }
        5 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_7c19(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
            );
        }
        6 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_1f3f(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 6),
            );
        }
        7 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_f7f9(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 7),
            );
        }
        8 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_8d3b(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 8),
            );
        }
        9 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_5c32(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 9),
            );
        }
        10 => {
            return CallBuiltinPointer_Lambda::call_TNode_Object_3d74(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_a411d::call(&raw const n, 10),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_c5d21(
    nodes: *const *mut Node,
    count: usize,
    f: CallRuntime_Lambda,
) -> *mut Node {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_0b81f { nodes };
    match count.wrapping_sub(1) {
        0 => return CallRuntime_Lambda::call_TNode_Object(&raw const f, context),
        1 => {
            return CallRuntime_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
            );
        }
        2 => {
            return CallRuntime_Lambda::call_TNode_Object_af4a(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
            );
        }
        3 => {
            return CallRuntime_Lambda::call_TNode_Object_c94e(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
            );
        }
        4 => {
            return CallRuntime_Lambda::call_TNode_Object_24cc(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
            );
        }
        5 => {
            return CallRuntime_Lambda::call_TNode_Object_e7a5(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
            );
        }
        6 => {
            return CallRuntime_Lambda::call_TNode_Object_b84e(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 6),
            );
        }
        7 => {
            return CallRuntime_Lambda::call_TNode_Object_d9aa(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 7),
            );
        }
        8 => {
            return CallRuntime_Lambda::call_TNode_Object_fb3c(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 8),
            );
        }
        9 => {
            return CallRuntime_Lambda::call_TNode_Object_b936(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 9),
            );
        }
        10 => {
            return CallRuntime_Lambda::call_TNode_Object_1d1b(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_0b81f::call(&raw const n, 10),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_1bccf(
    nodes: *const *mut Node,
    count: usize,
    f: TailCallRuntime_Lambda,
) {
    let context = As_Object(*nodes.add(0));
    let n = local_WithArguments_Lambda_Lambda_115_b29e1 { nodes };
    match count.wrapping_sub(1) {
        0 => {
            TailCallRuntime_Lambda::call_TNode_Object(&raw const f, context);
            return;
        }
        1 => {
            TailCallRuntime_Lambda::call_TNode_Object_TNode_Object(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
            );
            return;
        }
        2 => {
            TailCallRuntime_Lambda::call_TNode_Object_a162(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
            );
            return;
        }
        3 => {
            TailCallRuntime_Lambda::call_TNode_Object_2f5b(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
            );
            return;
        }
        4 => {
            TailCallRuntime_Lambda::call_TNode_Object_309c(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
            );
            return;
        }
        5 => {
            TailCallRuntime_Lambda::call_TNode_Object_ba01(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
            );
            return;
        }
        6 => {
            TailCallRuntime_Lambda::call_TNode_Object_c88c(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 6),
            );
            return;
        }
        7 => {
            TailCallRuntime_Lambda::call_TNode_Object_c9ba(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 7),
            );
            return;
        }
        8 => {
            TailCallRuntime_Lambda::call_TNode_Object_1e51(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 8),
            );
            return;
        }
        9 => {
            TailCallRuntime_Lambda::call_TNode_Object_543c(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 9),
            );
            return;
        }
        10 => {
            TailCallRuntime_Lambda::call_TNode_Object_83bf(
                &raw const f,
                context,
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 1),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 2),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 3),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 4),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 5),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 6),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 7),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 8),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 9),
                local_WithArguments_Lambda_Lambda_115_b29e1::call(&raw const n, 10),
            );
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_b29e1 {
    pub nodes: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_0b81f {
    pub nodes: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_a411d {
    pub nodes: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_31655 {
    pub nodes: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_7b60e {
    pub nodes: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_WithArguments_Lambda_Lambda_115_15b13 {
    pub nodes: *const *mut Node,
}

impl local_WithArguments_Lambda_Lambda_115_7b60e {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

impl local_WithArguments_Lambda_Lambda_115_31655 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

impl local_WithArguments_Lambda_Lambda_115_15b13 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

impl local_WithArguments_Lambda_Lambda_115_a411d {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

impl local_WithArguments_Lambda_Lambda_115_0b81f {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

impl local_WithArguments_Lambda_Lambda_115_b29e1 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode_Object { As_Object(*(*this).nodes.add(i)) }
}

pub unsafe fn Mask_u32(shift: isize, size: isize) -> u32 {
    (1usize.wrapping_shl(size as u32).wrapping_sub(1) as u32).wrapping_shl(shift as u32)
}

pub unsafe fn Mask_usize(shift: isize, size: isize) -> usize {
    1usize.wrapping_shl(size as u32).wrapping_sub(1).wrapping_shl(shift as u32)
}

pub unsafe fn Begin(state: *mut CodeAssemblerState, is_macro: bool) -> *mut Function {
    let p_1 = rt::operator_new(size_of::<Function>()) as *mut Function;
    Function::ctor(p_1, state, is_macro);
    p_1
}

pub unsafe fn End(function: *mut Function) {
    if !function.is_null() {
        Function::dtor(function);
        rt::operator_delete(function as *mut rt::c_void);
    }
}

pub unsafe fn BeginBuiltin(
    state: *mut CodeAssemblerState,
    builtin: Builtin,
    name: *const i8,
    file: *const i8,
    line: isize,
) {
    CodeAssemblerState::SetInitialDebugInformation(state, name, file, line as i32);
    {
        rt::temp!(t_1, CodeStubAssembler);
        CodeStubAssembler::ctor(t_1.p(), state);
        CodeStubAssembler::EmitBuiltinProlog(t_1.live(), builtin);
    }
}

pub unsafe fn NewBlock(function: *mut Function, phi_count: usize, is_deferred: bool) -> *mut Block {
    vector_unique_ptr_Block::push_back(
        &raw mut (*function).blocks,
        &mut rt::scoped(make_unique_Block_5ed7(
            function,
            phi_count,
            if is_deferred { CodeAssemblerLabel::kDeferred } else { CodeAssemblerLabel::kNonDeferred },
        ))
        .0,
    );
    (*vector_unique_ptr_Block::back(&raw mut (*function).blocks)).get()
}

pub unsafe fn Goto(function: *mut Function, block: *mut Block, values: *const *mut Node, count: usize) {
    {
        rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
        ToVector(t_1.p(), values, count);
        CodeAssemblerParameterizedLabelBase::AddInputs(block as *mut CodeAssemblerParameterizedLabelBase, t_1.live());
    }
    CodeAssembler::Goto(
        function as *mut CodeAssembler,
        CodeAssemblerParameterizedLabelBase::plain_label(block as *mut CodeAssemblerParameterizedLabelBase),
    );
}

pub unsafe fn Bind(
    function: *mut Function,
    block: *mut Block,
    representations: *const u8,
    phis: *mut *mut Node,
    count: usize,
) -> bool {
    if !CodeAssemblerParameterizedLabelBase::is_used(block as *const CodeAssemblerParameterizedLabelBase) {
        return false;
    }
    CodeStubAssembler::Bind(
        function as *mut CodeStubAssembler,
        CodeAssemblerParameterizedLabelBase::plain_label(block as *mut CodeAssemblerParameterizedLabelBase),
    );
    let mut all = vector_MachineRepresentation::new();
    let _all = rt::guard(&raw mut all);
    for i in 0..count {
        vector_MachineRepresentation::push_back(&raw mut all, &mut FromRust(*representations.add(i)));
    }
    let nodes: *const __Cr_vector_Node_ptr_6063a = CodeAssemblerParameterizedLabelBase::CreatePhis(
        block as *mut CodeAssemblerParameterizedLabelBase,
        &mut rt::scoped(vector_MachineRepresentation::new_vector_MachineRepresentation_ref(&raw mut all)).0,
    );
    for i in 0..count {
        if !(*__Cr_vector_Node_ptr_6063a::op_index_const(nodes, i)).is_null() {
            *phis.add(i) = *__Cr_vector_Node_ptr_6063a::op_index_const(nodes, i);
        }
    }
    true
}

pub unsafe fn Branch(
    function: *mut Function,
    condition: *mut Node,
    if_true: *mut Block,
    true_values: *const *mut Node,
    true_count: usize,
    if_false: *mut Block,
    false_values: *const *mut Node,
    false_count: usize,
) {
    {
        rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
        ToVector(t_1.p(), true_values, true_count);
        CodeAssemblerParameterizedLabelBase::AddInputs(if_true as *mut CodeAssemblerParameterizedLabelBase, t_1.live());
    }
    {
        rt::temp!(t_2, __Cr_vector_Node_ptr_6063a);
        ToVector(t_2.p(), false_values, false_count);
        CodeAssemblerParameterizedLabelBase::AddInputs(
            if_false as *mut CodeAssemblerParameterizedLabelBase,
            t_2.live(),
        );
    }
    CodeAssembler::Branch_TNode_IntegralT(
        function as *mut CodeAssembler,
        TNode_IntegralT::new_BoolT(As_BoolT(condition)),
        CodeAssemblerParameterizedLabelBase::plain_label(if_true as *mut CodeAssemblerParameterizedLabelBase),
        CodeAssemblerParameterizedLabelBase::plain_label(if_false as *mut CodeAssemblerParameterizedLabelBase),
        branch_hint::kNone,
    );
}

pub unsafe fn NewLabel(function: *mut Function) -> *mut CodeAssemblerLabel {
    vector_unique_ptr_CodeAssemblerLabel::push_back(
        &raw mut (*function).labels,
        &mut rt::scoped(make_unique_f535(function)).0,
    );
    (*vector_unique_ptr_CodeAssemblerLabel::back(&raw mut (*function).labels)).get()
}

pub unsafe fn GotoLabel(function: *mut Function, label: *mut CodeAssemblerLabel) {
    CodeAssembler::Goto(function as *mut CodeAssembler, label);
}

pub unsafe fn BindLabel(function: *mut Function, label: *mut CodeAssemblerLabel) -> bool {
    if !CodeAssemblerLabel::is_used(label) {
        return false;
    }
    CodeStubAssembler::Bind(function as *mut CodeStubAssembler, label);
    true
}

pub unsafe fn NewVariable(function: *mut Function, representation: u8) -> *mut CodeAssemblerVariable {
    Function::NewVariable(function, FromRust(representation))
}

pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) { Function::DeleteVariable(variable); }

pub unsafe fn GetValue(variable: *mut CodeAssemblerVariable) -> *mut Node { CodeAssemblerVariable::value(variable) }

pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) { Function::SetValue(variable, value); }

pub unsafe fn NewHandler(function: *mut Function) -> *mut Handler {
    vector_unique_ptr_Handler::push_back(
        &raw mut (*function).handlers,
        &mut rt::scoped(make_unique_Handler_Function_ptr_ref_Type_0(function, CodeAssemblerLabel::kDeferred)).0,
    );
    (*vector_unique_ptr_Handler::back(&raw mut (*function).handlers)).get()
}

pub unsafe fn PushHandler(function: *mut Function, handler: *mut Handler) { Function::PushHandler(function, handler); }

pub unsafe fn PopHandler(function: *mut Function) { Function::PopHandler(function); }

pub unsafe fn IsHandlerUsed(handler: *mut Handler) -> bool {
    CodeAssemblerParameterizedLabelBase::is_used(handler as *const CodeAssemblerParameterizedLabelBase)
}

pub unsafe fn BindHandler(function: *mut Function, handler: *mut Handler) -> *mut Node {
    let mut exception = TNode_JSAny::new();
    CodeStubAssembler::Bind_JSAny(
        function as *mut CodeStubAssembler,
        handler as *mut CodeAssemblerExceptionHandlerLabel,
        &raw mut exception,
    );
    exception.to_Node_ptr()
}

pub unsafe fn Parameter(function: *mut Function, index: isize) -> *mut Node {
    Function::UntypedParameter(function, index as i32)
}

pub unsafe fn JSContext(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::GetJSCallContextParamIndex(Function::JSParameterCount(function)))
}

pub unsafe fn JSNewTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::GetJSCallNewTargetParamIndex(Function::JSParameterCount(function)))
}

pub unsafe fn JSTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::kJSCallClosureParamIndex)
}

pub unsafe fn JSReceiver(function: *mut Function) -> *mut Node { Function::UntypedParameter(function, 0) }

pub unsafe fn GetArguments(mut function: *mut Function, arguments: *mut *mut Node) {
    let argc = CodeAssembler::UncheckedParameter_Word32T(
        function as *mut CodeAssembler,
        Linkage::GetJSCallArgCountParamIndex(Function::JSParameterCount(function)),
    );
    let length = CodeAssembler::ChangeInt32ToIntPtr(
        function as *mut CodeAssembler,
        TNode_Word32T::new_Int32T(CodeAssembler::UncheckedCast_Int32T_Word32T(function as *mut CodeAssembler, argc)),
    );
    let frame = CodeAssembler::UncheckedCast_RawPtrT_RawPtrT(
        function as *mut CodeAssembler,
        CodeAssembler::LoadFramePointer(function as *mut CodeAssembler),
    );
    let mut torque_arguments = CodeStubAssembler::GetFrameArguments(
        function as *mut CodeStubAssembler,
        frame,
        length,
        code_stub_assembler_frame_arguments_argc_type::kCountIncludesReceiver,
    );
    optional_CodeStubArguments::emplace_Function_ptr_ref_20a9(
        &raw mut (*function).arguments,
        &raw mut function,
        &raw mut torque_arguments,
    );
    *arguments.add(0) = torque_arguments.frame.to_Node_ptr();
    *arguments.add(1) = torque_arguments.base.to_Node_ptr();
    *arguments.add(2) = torque_arguments.length.to_Node_ptr();
    *arguments.add(3) = torque_arguments.actual_count.to_Node_ptr();
}

pub unsafe fn GetArgumentsReceiver(function: *mut Function) -> *mut Node {
    CodeStubArguments::GetReceiver(optional_CodeStubArguments::op_arrow(&raw mut (*function).arguments)).to_Node_ptr()
}

pub unsafe fn PopAndReturn(function: *mut Function, value: *mut Node) {
    CodeStubArguments::PopAndReturn(
        optional_CodeStubArguments::op_arrow(&raw mut (*function).arguments),
        As_JSAny(value),
    );
}

pub unsafe fn CallBuiltin(
    function: *mut Function,
    builtin: Builtin,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_c2c8c(
        arguments,
        count,
        CallBuiltin_Lambda { function, builtin },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltin_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

impl CallBuiltin_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_2f2f(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_b1e6(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb25(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_a6c2(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0519(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_5a9d(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0cf5(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_7ed8(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1791(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_3c0a(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0b74(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_0268(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c6fc(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_9f5c(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f3fb(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_c29c(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a563(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltin_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) -> *mut Node {
        CodeAssembler::CallBuiltin_Object((*this).function as *mut CodeAssembler, (*this).builtin, args).to_Node_ptr()
    }
}

pub unsafe fn CallBuiltinVoid(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_86370(
        arguments,
        count,
        CallBuiltinVoid_Lambda { function, builtin },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinVoid_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

impl CallBuiltinVoid_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_e1ea(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_c55b(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fe80(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_70f4(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_951a(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_a0c9(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_cb03(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_0802(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8647(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_1b34(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_609f(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_9297(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_e3c8(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_4922(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ad9b(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_5958(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_09cc(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) {
        CodeAssembler::CallBuiltinVoid_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode_Object, args_2: TNode_Object) {
        CodeAssembler::CallBuiltinVoid_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) {
        CodeAssembler::CallBuiltinVoid((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

pub unsafe fn TailCallBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_18127(
        arguments,
        count,
        TailCallBuiltin_Lambda { function, builtin },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallBuiltin_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

impl TailCallBuiltin_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_631e(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_2e39(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b861(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_ab55(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_6b22(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_cf0c(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b4c0(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_9e6d(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_91c1(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_6b69(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8006(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_e71f(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_2c2f(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_a0af(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b3b8(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_4901(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_7c7a(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) {
        CodeAssembler::TailCallBuiltin_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode_Object, args_2: TNode_Object) {
        CodeAssembler::TailCallBuiltin_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) {
        CodeAssembler::TailCallBuiltin((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

pub unsafe fn TailCallJSBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    let _cmp = CmpEQImpl_usize_i32(count, 5);
    rt::check!(_cmp, V8_Fatal, c"count == 5");
    CodeAssembler::TailCallJSBuiltin(
        function as *mut CodeAssembler,
        builtin,
        As_Object(*arguments.add(0)),
        As_Object(*arguments.add(1)),
        As_Object(*arguments.add(2)),
        As_Int32T(*arguments.add(3)),
        As_JSDispatchHandleT(*arguments.add(4)),
    );
}

pub unsafe fn CallBuiltinPointer(
    function: *mut Function,
    type_: isize,
    target: *mut Node,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_e50a3(
        arguments,
        count,
        CallBuiltinPointer_Lambda { function, type_, target },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointer_Lambda {
    pub function: *mut Function,
    pub type_: isize,
    pub target: *mut Node,
}

impl CallBuiltinPointer_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_3d74(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_681e(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_5c32(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_6d90(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8d3b(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_ef20(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f7f9(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_2bbb(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1f3f(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_28b8(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_7c19(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_aaa4(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1918(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_376d(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_3f7e(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_1e38(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ce2f(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
            args_3,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
            args_2,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) -> *mut Node {
        CodeAssembler::CallBuiltinPointer_Object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType((*this).type_ as usize)),
            As_Smi((*this).target),
            args,
        )
        .to_Node_ptr()
    }
}

pub unsafe fn CallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) -> *mut Node {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_c5d21(
        arguments,
        count,
        CallRuntime_Lambda { function, id },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntime_Lambda {
    pub function: *mut Function,
    pub id: isize,
}

impl CallRuntime_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_1d1b(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_ccbf(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b936(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_0e56(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb3c(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_3013(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_d9aa(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_6899(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b84e(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_048a(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_e7a5(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_c143(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_24cc(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_72aa(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c94e(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_599a(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_af4a(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
    ) -> *mut Node {
        CodeAssembler::CallRuntime_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
        )
        .to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) -> *mut Node {
        CodeAssembler::CallRuntime_Object(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
        )
        .to_Node_ptr()
    }
}

pub unsafe fn TailCallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) {
    local_WithArguments_Lambda_Node_ptr_ptr_usize_Lambda_113_1bccf(
        arguments,
        count,
        TailCallRuntime_Lambda { function, id },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallRuntime_Lambda {
    pub function: *mut Function,
    pub id: isize,
}

impl TailCallRuntime_Lambda {
    #[inline]
    pub unsafe fn call_TNode_Object_83bf(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
        args_11: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_d4bd(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_543c(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
        args_10: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_71f7(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1e51(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
        args_9: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_c139(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c9ba(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
        args_8: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_5d33(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c88c(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_1f21(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ba01(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
        args_6: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_712f(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_309c(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
        args_5: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_e9dd(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_2f5b(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
        args_4: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_39b1(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a162(
        this: *const Self,
        args: TNode_Object,
        args_2: TNode_Object,
        args_3: TNode_Object,
    ) {
        CodeAssembler::TailCallRuntime_TNode_Object_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode_Object, args_2: TNode_Object) {
        CodeAssembler::TailCallRuntime_TNode_Object(
            (*this).function as *mut CodeAssembler,
            (*this).id as Runtime_FunctionId,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode_Object) {
        CodeAssembler::TailCallRuntime((*this).function as *mut CodeAssembler, (*this).id as Runtime_FunctionId, args);
    }
}

pub unsafe fn Projection(function: *mut Function, index: isize, pair: *mut Node) -> *mut Node {
    Function::Projection(function, index as i32, pair)
}

pub unsafe fn Return(function: *mut Function, values: *const *mut Node, count: usize) {
    let assembler = Function::raw_assembler(function);
    match count {
        1 => {
            RawMachineAssembler::Return(assembler, *values.add(0));
            return;
        }
        2 => {
            RawMachineAssembler::Return_Node_ptr_Node_ptr(assembler, *values.add(0), *values.add(1));
            return;
        }
        3 => {
            RawMachineAssembler::Return_Node_ptr_Node_ptr_Node_ptr(
                assembler,
                *values.add(0),
                *values.add(1),
                *values.add(2),
            );
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn SmiConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::SmiConstant(function as *mut CodeAssembler, value as i32).to_Node_ptr()
}

pub unsafe fn NumberConstant(function: *mut Function, value: f64) -> *mut Node {
    CodeAssembler::NumberConstant(function as *mut CodeAssembler, value).to_Node_ptr()
}

pub unsafe fn StringConstant(function: *mut Function, value: *const i8) -> *mut Node {
    CodeAssembler::StringConstant(function as *mut CodeAssembler, value).to_Node_ptr()
}

pub unsafe fn IntPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::IntPtrConstant(function as *mut CodeAssembler, value).to_Node_ptr()
}

pub unsafe fn UintPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::UintPtrConstant(function as *mut CodeAssembler, value as usize).to_Node_ptr()
}

pub unsafe fn Int32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::Int32Constant(function as *mut CodeAssembler, value as i32).to_Node_ptr()
}

pub unsafe fn Uint32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::Uint32Constant(function as *mut CodeAssembler, value as u32).to_Node_ptr()
}

pub unsafe fn Int64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::Int64Constant(function as *mut CodeAssembler, value).to_Node_ptr()
}

pub unsafe fn Uint64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::Uint64Constant(function as *mut CodeAssembler, value as usize).to_Node_ptr()
}

pub unsafe fn BoolConstant(function: *mut Function, value: bool) -> *mut Node {
    CodeAssembler::BoolConstant(function as *mut CodeAssembler, value).to_Node_ptr()
}

pub unsafe fn DecodeWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::DecodeWord32(
        function as *mut CodeStubAssembler,
        As_Word32T(word),
        shift as u32,
        Mask_u32(shift, size),
    )
    .to_Node_ptr()
}

pub unsafe fn DecodeWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::DecodeWord(
        function as *mut CodeStubAssembler,
        As_WordT(word),
        shift as u32,
        Mask_usize(shift, size),
    )
    .to_Node_ptr()
}

pub unsafe fn DecodeWord32FromWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::TruncateIntPtrToInt32(
        function as *mut CodeStubAssembler,
        As_IntPtrT(DecodeWord(function, shift, size, word)),
    )
    .to_Node_ptr()
}

pub unsafe fn DecodeWordFromWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    DecodeWord(
        function,
        shift,
        size,
        CodeAssembler::ChangeUint32ToWord(function as *mut CodeAssembler, As_Word32T(word)).to_Node_ptr(),
    )
}

pub unsafe fn UpdateWord32(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::UpdateWord32(
        function as *mut CodeStubAssembler,
        As_Word32T(word),
        As_Uint32T(value),
        shift as u32,
        Mask_u32(shift, size),
        starts_as_zero,
    )
    .to_Node_ptr()
}

pub unsafe fn UpdateWord(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::UpdateWord(
        function as *mut CodeStubAssembler,
        As_WordT(word),
        As_UintPtrT(value),
        shift as u32,
        Mask_usize(shift, size),
        starts_as_zero,
    )
    .to_Node_ptr()
}

pub unsafe fn UpdateWord32InWord(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    UpdateWord(
        function,
        shift,
        size,
        word,
        CodeAssembler::ChangeUint32ToWord(
            function as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(As_Uint32T(value)),
        )
        .to_Node_ptr(),
        starts_as_zero,
    )
}

pub unsafe fn UpdateWordInWord32(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::TruncateIntPtrToInt32(
        function as *mut CodeStubAssembler,
        As_IntPtrT(UpdateWord(
            function,
            shift,
            size,
            CodeAssembler::ChangeUint32ToWord(function as *mut CodeAssembler, As_Word32T(word)).to_Node_ptr(),
            value,
            starts_as_zero,
        )),
    )
    .to_Node_ptr()
}

pub unsafe fn BitcastSmiToWord(function: *mut Function, smi: *mut Node) -> *mut Node {
    CodeAssembler::BitcastTaggedToWordForTagAndSmiBits(function as *mut CodeAssembler, As_84bb(smi)).to_Node_ptr()
}

pub unsafe fn BitcastWordToSmi(function: *mut Function, word: *mut Node) -> *mut Node {
    CodeAssembler::BitcastWordToTaggedSigned(function as *mut CodeAssembler, As_WordT(word)).to_Node_ptr()
}

pub unsafe fn Unreachable(function: *mut Function) { CodeAssembler::Unreachable(function as *mut CodeAssembler); }

pub unsafe fn DebugBreak(function: *mut Function) { CodeAssembler::DebugBreak(function as *mut CodeAssembler); }

pub unsafe fn PrintError(function: *mut Function, message: *const i8) {
    CodeStubAssembler::PrintErr(function as *mut CodeStubAssembler, message);
}

pub unsafe fn FailAssert(function: *mut Function, message: *const i8, file: *const i8, line: isize) {
    let mut stack = rt::room!(vector_pair_const_i8_ptr_i32);
    vector_pair_const_i8_ptr_i32::ctor(
        &raw mut stack,
        CodeAssembler::GetMacroSourcePositionStack(function as *const CodeAssembler),
    );
    let _stack = rt::guard(&raw mut stack);
    vector_pair_const_i8_ptr_i32::__Cr_push_back_pair_const_i8_ptr_i32_ref_aebd7(
        &raw mut stack,
        &mut pair_const_i8_ptr_i32::new_i8_ptr_ref_i32_0(file, line as i32),
    );
    CodeStubAssembler::FailAssert(
        function as *mut CodeStubAssembler,
        message,
        &raw const stack,
        initializer_list_pair_TNode_Object_const_i8_ptr::new(),
    );
}

pub unsafe fn SetSourcePosition(function: *mut Function, file: *const i8, line: isize) {
    CodeAssembler::SetSourcePosition(function as *mut CodeAssembler, file, line as i32);
}

// A node that is made only if somebody needs it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyNode {
    pub run: Option<unsafe fn(*const LazyNode) -> *mut Node>,
}

// One that calls a function of C++.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyFunction_Smi {
    pub base: LazyNode,
    pub function_: __Cr_function_fn_2a477,
}

impl rt::Destroy for LazyFunction_Smi {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyFunction_Smi) { LazyFunction_Smi::dtor(this) }
}

impl LazyFunction_Smi {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_2a477::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyFunction_JSAny {
    pub base: LazyNode,
    pub function_: __Cr_function_fn_a1118,
}

impl rt::Destroy for LazyFunction_JSAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyFunction_JSAny) { LazyFunction_JSAny::dtor(this) }
}

impl LazyFunction_JSAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_a1118::dtor(&raw mut (*this).function_); }
}

impl LazyFunction_Smi {
    #[inline]
    pub unsafe fn new(function: *mut __Cr_function_fn_2a477) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: __Cr_function_fn_2a477::__Cr_new_function_fn_ref_7457f(function),
        }
    }
}

impl LazyFunction_JSAny {
    #[inline]
    pub unsafe fn new(function: *mut __Cr_function_fn_a1118) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: __Cr_function_fn_a1118::__Cr_new_function_fn_ref_8363b(function),
        }
    }
}

impl LazyFunction_Smi {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const LazyNode { this as *const LazyNode }
}

impl LazyFunction_JSAny {
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const LazyNode { this as *const LazyNode }
}

impl LazyFunction_Smi {
    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        __Cr_function_fn_2a477::call(&raw const (*(self_ as *const Self)).function_).to_Node_ptr()
    }
}

impl LazyFunction_JSAny {
    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        __Cr_function_fn_a1118::call(&raw const (*(self_ as *const Self)).function_).to_Node_ptr()
    }
}

// Torque's integer literals have no size, so they are an i128 in Rust. All
// other constexpr integers are an isize.
#[inline]
pub unsafe fn ToInt128(value: IntegerLiteral) -> i128 {
    let absolute_value = value.absolute_value() as i128;
    if value.is_negative() { absolute_value.wrapping_neg() } else { absolute_value }
}

#[inline]
pub unsafe fn ToLiteral(value: i128) -> IntegerLiteral {
    IntegerLiteral::new(value < 0, if value < 0 { value.wrapping_neg() } else { value } as usize)
}
