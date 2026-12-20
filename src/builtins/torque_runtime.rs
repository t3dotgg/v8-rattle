// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/torque-runtime.cc, src/builtins/torque-runtime.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::functional::{Destroy_2, __policy_func, __policy_storage, function_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{make_unique_7, make_unique_8, make_unique_code_assembler};
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorMachineRepresentation, VectorNodePtrAllocator_2, VectorStrPairAllocatorI32};
use crate::src::base::logging::{cmp_eq_impl_13, unreachable, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, JSDispatchHandleT, RawPtrT, TNode, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerParameterizedLabel,
    CodeAssemblerParameterizedLabelBase, CodeAssemblerState, CodeAssemblerVariable,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::objects::Object;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionObject};
#[cfg(feature = "builtins")]
use crate::lib::utility::PairObjectTNodeStr;
#[cfg(feature = "builtins")]
use crate::lib::vector::{VectorBlockUniquePtrAllocator, VectorCodeAssemblerLabelUniquePtrAllocator, VectorHandler};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::torque_runtime::{Mask_u32, Mask_usize};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, FrameArgumentsArgcType};

/// A node that is made only if somebody needs it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyNode {
    pub run: Option<unsafe fn(*const LazyNode) -> *mut Node>,
}

/// One that calls a function of C++.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyFunction<T> {
    pub base: LazyNode,
    pub function_: function_2<TNode<T>>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> LazyFunction<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_2,
    {
        function_2::<TNode<T>>::destroy(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const LazyNode { this as *const LazyNode }
}

impl<T: Copy> rt::Destroy for LazyFunction<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyFunction<T>) { LazyFunction::<T>::dtor(this) }
}

/// Torque's integer literals have no size, so they are an i128 in Rust. All
/// other constexpr integers are an isize.
#[inline]
pub unsafe fn ToInt128(value: IntegerLiteral) -> i128 {
    let absolute_value = value.absolute_value() as i128;
    if value.is_negative() { absolute_value.wrapping_neg() } else { absolute_value }
}

#[inline]
pub unsafe fn ToLiteral(value: i128) -> IntegerLiteral {
    IntegerLiteral::with_negative(value < 0, if value < 0 { value.wrapping_neg() } else { value } as usize)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: CodeAssemblerParameterizedLabelBase,
}

pub trait Construct<T, U, V>: Sized {
    unsafe fn construct(this: *mut Self, heap: *mut T, local_marking_worklist: U, collection_type: V);
}

impl Block {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: usize, p3: CodeAssemblerLabelType) {
        CodeAssemblerParameterizedLabelBase::construct(this as *mut CodeAssemblerParameterizedLabelBase, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerParameterizedLabelBase::destroy(this as *mut CodeAssemblerParameterizedLabelBase);
    }
}

impl Construct<CodeAssembler, usize, CodeAssemblerLabelType> for Block {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut CodeAssembler, p2: usize, p3: CodeAssemblerLabelType) {
        Block::ctor(this, p1, p2, p3)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Block {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Block::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handler {
    pub base: CodeAssemblerParameterizedLabel,
}

pub trait Construct_2<T, U>: Sized {
    unsafe fn construct(this: *mut Self, isolate_group: *mut T, config: U);
}

impl Handler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabelType) {
        CodeAssemblerParameterizedLabel::construct(this as *mut CodeAssemblerParameterizedLabel, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerParameterizedLabel::destroy(this as *mut CodeAssemblerParameterizedLabel);
    }
}

impl Construct_2<CodeAssembler, CodeAssemblerLabelType> for Handler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabelType) {
        Handler::ctor(this, p1, p2)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Handler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Handler::dtor(this) }
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub base: CodeStubAssembler,
    pub blocks: VectorBlockUniquePtrAllocator,
    pub labels: VectorCodeAssemblerLabelUniquePtrAllocator,
    pub handlers: VectorHandler,
    pub arguments: optional<CodeStubArguments>,
    pub is_macro_: bool,
}

#[cfg(feature = "builtins")]
impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, is_macro: bool) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).blocks = VectorBlockUniquePtrAllocator::new();
        (*this).labels = VectorCodeAssemblerLabelUniquePtrAllocator::new();
        (*this).handlers = VectorHandler::new();
        (*this).arguments = optional::<CodeStubArguments>::new();
        (*this).is_macro_ = is_macro;
        if (*this).is_macro_ {
            CodeAssembler::push_source_position(this as *mut CodeAssembler);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).is_macro_ {
            CodeAssembler::pop_source_position(this as *mut CodeAssembler);
        }
        VectorHandler::destroy_12(&raw mut (*this).handlers);
        VectorCodeAssemblerLabelUniquePtrAllocator::destroy_12(&raw mut (*this).labels);
        VectorBlockUniquePtrAllocator::destroy_12(&raw mut (*this).blocks);
        CodeStubAssembler::destroy(this as *mut CodeStubAssembler);
    }

    /// CodeAssembler and its parts let only this class do these.
    #[inline]
    pub unsafe fn raw_assembler(this: *mut Self) -> *mut RawMachineAssembler {
        CodeAssembler::raw_assembler(this as *const CodeAssembler)
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, index: i32, pair: *mut Node) -> *mut Node {
        CodeAssembler::projection_i32(this as *mut CodeAssembler, index, pair)
    }

    #[inline]
    pub unsafe fn PushHandler(this: *mut Self, handler: *mut Handler) {
        CodeAssemblerState::push_exception_handler(
            CodeAssembler::state(this as *mut CodeAssembler),
            handler as *mut CodeAssemblerParameterizedLabel,
        );
    }

    #[inline]
    pub unsafe fn PopHandler(this: *mut Self) {
        CodeAssemblerState::pop_exception_handler(CodeAssembler::state(this as *mut CodeAssembler));
    }

    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, representation: MachineRepresentation) -> *mut CodeAssemblerVariable {
        let p = rt::operator_new(size_of::<CodeAssemblerVariable>()) as *mut CodeAssemblerVariable;
        CodeAssemblerVariable::construct(p, this as *mut CodeAssembler, representation);
        p
    }

    #[inline]
    pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) {
        if !variable.is_null() {
            CodeAssemblerVariable::destroy(variable);
            rt::operator_delete(variable as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) {
        CodeAssemblerVariable::bind(variable, value);
    }

    #[inline]
    pub unsafe fn JSParameterCount(this: *mut Self) -> i32 {
        CallDescriptor::js_parameter_count(RawMachineAssembler::call_descriptor(Self::raw_assembler(this))) as i32
    }

    #[inline]
    pub unsafe fn UntypedParameter(this: *mut Self, index: i32) -> *mut Node {
        CodeAssembler::unchecked_parameter::<Object>(this as *mut CodeAssembler, index).to_node_ptr()
    }
}

pub unsafe fn As<T: Copy>(node: *mut Node) -> TNode<T> { TNode::unchecked_cast(node) }

pub unsafe fn FromRust(representation: u8) -> MachineRepresentation {
    // The order of Rust's `Rep`.
    *(FromRust_kRepresentations.p() as *const MachineRepresentation).offset(representation as isize)
}

/// The order of Rust's `Rep`.
pub static FromRust_kRepresentations: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    MachineRepresentation::Word32,
    MachineRepresentation::Word64,
    MachineRepresentation::TaggedSigned,
    MachineRepresentation::TaggedPointer,
    MachineRepresentation::Tagged,
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Simd128,
]);

#[cfg(feature = "builtins")]
pub unsafe fn ToVector(ret: *mut VectorNodePtrAllocator_2, nodes: *const *mut Node, count: usize) {
    VectorNodePtrAllocator_2::construct_with_first_first::<*const *mut Node, *const *mut Node>(
        ret,
        nodes,
        nodes.add(count),
    );
}

/// Calls `f` with the context and the other arguments, each on its own, as
/// CodeAssembler's templates have them.
pub unsafe fn WithArguments<F: Copy>(nodes: *const *mut Node, count: usize, f: F) -> *mut Node
where
    F: Call_11 + Call_10 + Call_9 + Call_8 + Call_7 + Call_6 + Call_5 + Call_4 + Call_3 + Call_2 + Call,
{
    let context = As::<Object>(*nodes.add(0));
    let n = WithArguments_Lambda::<F> { nodes, _of: std::marker::PhantomData };
    match count.wrapping_sub(1) {
        0 => return <F as Call_11>::call(&raw const f, context),
        1 => return <F as Call_10>::call(&raw const f, context, WithArguments_Lambda::<F>::call(&raw const n, 1)),
        2 => {
            return <F as Call_9>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
            );
        }
        3 => {
            return <F as Call_8>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
            );
        }
        4 => {
            return <F as Call_7>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
            );
        }
        5 => {
            return <F as Call_6>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
            );
        }
        6 => {
            return <F as Call_5>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
            );
        }
        7 => {
            return <F as Call_4>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
            );
        }
        8 => {
            return <F as Call_3>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
            );
        }
        9 => {
            return <F as Call_2>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
                WithArguments_Lambda::<F>::call(&raw const n, 9),
            );
        }
        10 => {
            return <F as Call>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
                WithArguments_Lambda::<F>::call(&raw const n, 9),
                WithArguments_Lambda::<F>::call(&raw const n, 10),
            );
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn WithArguments_2<F: Copy>(nodes: *const *mut Node, count: usize, f: F)
where
    F: Call_22 + Call_21 + Call_20 + Call_19 + Call_18 + Call_17 + Call_16 + Call_15 + Call_14 + Call_13 + Call_12,
{
    let context = As::<Object>(*nodes.add(0));
    let n = WithArguments_Lambda::<F> { nodes, _of: std::marker::PhantomData };
    match count.wrapping_sub(1) {
        0 => {
            <F as Call_22>::call(&raw const f, context);
            return;
        }
        1 => {
            <F as Call_21>::call(&raw const f, context, WithArguments_Lambda::<F>::call(&raw const n, 1));
            return;
        }
        2 => {
            <F as Call_20>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
            );
            return;
        }
        3 => {
            <F as Call_19>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
            );
            return;
        }
        4 => {
            <F as Call_18>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
            );
            return;
        }
        5 => {
            <F as Call_17>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
            );
            return;
        }
        6 => {
            <F as Call_16>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
            );
            return;
        }
        7 => {
            <F as Call_15>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
            );
            return;
        }
        8 => {
            <F as Call_14>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
            );
            return;
        }
        9 => {
            <F as Call_13>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
                WithArguments_Lambda::<F>::call(&raw const n, 9),
            );
            return;
        }
        10 => {
            <F as Call_12>::call(
                &raw const f,
                context,
                WithArguments_Lambda::<F>::call(&raw const n, 1),
                WithArguments_Lambda::<F>::call(&raw const n, 2),
                WithArguments_Lambda::<F>::call(&raw const n, 3),
                WithArguments_Lambda::<F>::call(&raw const n, 4),
                WithArguments_Lambda::<F>::call(&raw const n, 5),
                WithArguments_Lambda::<F>::call(&raw const n, 6),
                WithArguments_Lambda::<F>::call(&raw const n, 7),
                WithArguments_Lambda::<F>::call(&raw const n, 8),
                WithArguments_Lambda::<F>::call(&raw const n, 9),
                WithArguments_Lambda::<F>::call(&raw const n, 10),
            );
            return;
        }
        _ => {}
    }
    unreachable!()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithArguments_Lambda<F> {
    pub nodes: *const *mut Node,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy> WithArguments_Lambda<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize) -> TNode<Object> { As::<Object>(*(*this).nodes.add(i)) }
}

/// `is_macro`: source positions in it don't count for the caller.
#[cfg(feature = "builtins")]
pub unsafe fn Begin(state: *mut CodeAssemblerState, is_macro: bool) -> *mut Function {
    let p = rt::operator_new(size_of::<Function>()) as *mut Function;
    Function::ctor(p, state, is_macro);
    p
}

#[cfg(feature = "builtins")]
pub unsafe fn End(function: *mut Function) {
    if !function.is_null() {
        Function::dtor(function);
        rt::operator_delete(function as *mut rt::c_void);
    }
}

/// What comes before the code of a builtin.
#[cfg(feature = "builtins")]
pub unsafe fn BeginBuiltin(
    state: *mut CodeAssemblerState,
    builtin: Builtin,
    name: *const i8,
    file: *const i8,
    line: isize,
) {
    CodeAssemblerState::set_initial_debug_information(state, name, file, line as i32);
    {
        rt::temp!(t, CodeStubAssembler);
        CodeStubAssembler::construct(t.p(), state);
        CodeStubAssembler::emit_builtin_prolog(t.live(), builtin);
    }
}

// Labels.

/// Labels. `Bind..` does nothing if nobody jumps there, and says so.
#[cfg(feature = "builtins")]
pub unsafe fn NewBlock(function: *mut Function, phi_count: usize, is_deferred: bool) -> *mut Block {
    VectorBlockUniquePtrAllocator::push_back_move(
        &raw mut (*function).blocks,
        &mut rt::scoped(make_unique_8::<CodeAssembler, usize, CodeAssemblerLabelType, Block>(
            function as *mut CodeAssembler,
            phi_count,
            if is_deferred { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred },
        ))
        .0,
    );
    (*VectorBlockUniquePtrAllocator::back(&raw mut (*function).blocks)).get()
}

#[cfg(feature = "builtins")]
pub unsafe fn Goto(function: *mut Function, block: *mut Block, values: *const *mut Node, count: usize) {
    {
        rt::temp!(t, VectorNodePtrAllocator_2);
        ToVector(t.p(), values, count);
        CodeAssemblerParameterizedLabelBase::add_inputs(block as *mut CodeAssemblerParameterizedLabelBase, t.live());
    }
    CodeAssembler::goto(
        function as *mut CodeAssembler,
        CodeAssemblerParameterizedLabelBase::plain_label(block as *mut CodeAssemblerParameterizedLabelBase),
    );
}

/// Sets the phis that have values on all ways.
#[cfg(feature = "builtins")]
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
    CodeStubAssembler::bind(
        function as *mut CodeStubAssembler,
        CodeAssemblerParameterizedLabelBase::plain_label(block as *mut CodeAssemblerParameterizedLabelBase),
    );
    rt::scoped!(VectorMachineRepresentation, all = VectorMachineRepresentation::new());
    for i in 0..count {
        VectorMachineRepresentation::push_back_move_move_4(&raw mut all, FromRust(*representations.add(i)));
    }
    let nodes = CodeAssemblerParameterizedLabelBase::create_phis(
        block as *mut CodeAssemblerParameterizedLabelBase,
        &mut rt::scoped(VectorMachineRepresentation::new_move(&raw mut all)).0,
    );
    for i in 0..count {
        if !(*VectorNodePtrAllocator_2::index_const(nodes, i)).is_null() {
            *phis.add(i) = *VectorNodePtrAllocator_2::index_const(nodes, i);
        }
    }
    true
}

#[cfg(feature = "builtins")]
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
        rt::temp!(t, VectorNodePtrAllocator_2);
        ToVector(t.p(), true_values, true_count);
        CodeAssemblerParameterizedLabelBase::add_inputs(if_true as *mut CodeAssemblerParameterizedLabelBase, t.live());
    }
    {
        rt::temp!(t, VectorNodePtrAllocator_2);
        ToVector(t.p(), false_values, false_count);
        CodeAssemblerParameterizedLabelBase::add_inputs(if_false as *mut CodeAssemblerParameterizedLabelBase, t.live());
    }
    CodeAssembler::branch_integral_t(
        function as *mut CodeAssembler,
        TNode::<IntegralT>::from_t_node(As::<BoolT>(condition)),
        CodeAssemblerParameterizedLabelBase::plain_label(if_true as *mut CodeAssemblerParameterizedLabelBase),
        CodeAssemblerParameterizedLabelBase::plain_label(if_false as *mut CodeAssemblerParameterizedLabelBase),
        BranchHint::None,
    );
}

#[cfg(feature = "builtins")]
pub unsafe fn NewLabel(function: *mut Function) -> *mut CodeAssemblerLabel {
    VectorCodeAssemblerLabelUniquePtrAllocator::push_back_move(
        &raw mut (*function).labels,
        &mut rt::scoped(make_unique_code_assembler::<CodeAssemblerLabel>(
            function as *mut CodeAssembler,
            CodeAssemblerLabelType::NonDeferred,
        ))
        .0,
    );
    (*VectorCodeAssemblerLabelUniquePtrAllocator::back(&raw mut (*function).labels)).get()
}

#[cfg(feature = "builtins")]
pub unsafe fn GotoLabel(function: *mut Function, label: *mut CodeAssemblerLabel) {
    CodeAssembler::goto(function as *mut CodeAssembler, label);
}

#[cfg(feature = "builtins")]
pub unsafe fn BindLabel(function: *mut Function, label: *mut CodeAssemblerLabel) -> bool {
    if !CodeAssemblerLabel::is_used(label) {
        return false;
    }
    CodeStubAssembler::bind(function as *mut CodeStubAssembler, label);
    true
}

// Variables.

/// The representation of a variable or a phi is the index in Rust's `Rep`.
#[cfg(feature = "builtins")]
pub unsafe fn NewVariable(function: *mut Function, representation: u8) -> *mut CodeAssemblerVariable {
    Function::NewVariable(function, FromRust(representation))
}

#[cfg(feature = "builtins")]
pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) { Function::DeleteVariable(variable); }

pub unsafe fn GetValue(variable: *mut CodeAssemblerVariable) -> *mut Node { CodeAssemblerVariable::value(variable) }

#[cfg(feature = "builtins")]
pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) { Function::SetValue(variable, value); }

// Exceptions.

/// Exceptions of the calls between Push and Pop go to the handler.
#[cfg(feature = "builtins")]
pub unsafe fn NewHandler(function: *mut Function) -> *mut Handler {
    VectorHandler::push_back_move(
        &raw mut (*function).handlers,
        &mut rt::scoped(make_unique_7::<CodeAssembler, CodeAssemblerLabelType, Handler>(
            function as *mut CodeAssembler,
            CodeAssemblerLabelType::Deferred,
        ))
        .0,
    );
    (*VectorHandler::back(&raw mut (*function).handlers)).get()
}

#[cfg(feature = "builtins")]
pub unsafe fn PushHandler(function: *mut Function, handler: *mut Handler) { Function::PushHandler(function, handler); }

#[cfg(feature = "builtins")]
pub unsafe fn PopHandler(function: *mut Function) { Function::PopHandler(function); }

pub unsafe fn IsHandlerUsed(handler: *mut Handler) -> bool {
    CodeAssemblerParameterizedLabelBase::is_used(handler as *const CodeAssemblerParameterizedLabelBase)
}

#[cfg(feature = "builtins")]
pub unsafe fn BindHandler(function: *mut Function, handler: *mut Handler) -> *mut Node {
    let mut exception = TNode::<UnionHeapNumberBigInt>::new();
    CodeStubAssembler::bind_code_assembler_exception_handler_label(
        function as *mut CodeStubAssembler,
        handler as *mut CodeAssemblerParameterizedLabel,
        &raw mut exception,
    );
    exception.to_node_ptr()
}

// Parameters.

/// Parameters.
#[cfg(feature = "builtins")]
pub unsafe fn Parameter(function: *mut Function, index: isize) -> *mut Node {
    Function::UntypedParameter(function, index as i32)
}

#[cfg(feature = "builtins")]
pub unsafe fn JSContext(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::get_js_call_context_param_index(Function::JSParameterCount(function)))
}

#[cfg(feature = "builtins")]
pub unsafe fn JSNewTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(
        function,
        Linkage::get_js_call_new_target_param_index(Function::JSParameterCount(function)),
    )
}

#[cfg(feature = "builtins")]
pub unsafe fn JSTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::JS_CALL_CLOSURE_PARAM_INDEX)
}

#[cfg(feature = "builtins")]
pub unsafe fn JSReceiver(function: *mut Function) -> *mut Node { Function::UntypedParameter(function, 0) }

/// For a builtin with any number of arguments: the nodes of Torque's struct
/// Arguments. The other two are for such a builtin only.
#[cfg(feature = "builtins")]
pub unsafe fn GetArguments(mut function: *mut Function, arguments: *mut *mut Node) {
    let argc = CodeAssembler::unchecked_parameter::<Word32T>(
        function as *mut CodeAssembler,
        Linkage::get_js_call_arg_count_param_index(Function::JSParameterCount(function)),
    );
    let length = CodeAssembler::change_int32_to_int_ptr(
        function as *mut CodeAssembler,
        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::unchecked_cast_t_node::<Word32T, Int32T>(
            function as *mut CodeAssembler,
            argc,
        )),
    );
    let frame = CodeAssembler::unchecked_cast_t_node::<RawPtrT, RawPtrT>(
        function as *mut CodeAssembler,
        CodeAssembler::load_frame_pointer(function as *mut CodeAssembler),
    );
    let mut torque_arguments = CodeStubAssembler::get_frame_arguments(
        function as *mut CodeStubAssembler,
        frame,
        length,
        FrameArgumentsArgcType::CountIncludesReceiver,
    );
    optional::<CodeStubArguments>::emplace_function(
        &raw mut (*function).arguments,
        &raw mut function,
        &raw mut torque_arguments,
    );
    *arguments.add(0) = torque_arguments.frame.to_node_ptr();
    *arguments.add(1) = torque_arguments.base.to_node_ptr();
    *arguments.add(2) = torque_arguments.length.to_node_ptr();
    *arguments.add(3) = torque_arguments.actual_count.to_node_ptr();
}

#[cfg(feature = "builtins")]
pub unsafe fn GetArgumentsReceiver(function: *mut Function) -> *mut Node {
    CodeStubArguments::get_receiver(optional::<CodeStubArguments>::arrow_mut(&raw mut (*function).arguments))
        .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn PopAndReturn(function: *mut Function, value: *mut Node) {
    CodeStubArguments::pop_and_return(
        optional::<CodeStubArguments>::arrow_mut(&raw mut (*function).arguments),
        As::<UnionHeapNumberBigInt>(value),
    );
}

// Calls.

/// Calls. The first argument is the context, or no node.
#[cfg(feature = "builtins")]
pub unsafe fn CallBuiltin(
    function: *mut Function,
    builtin: Builtin,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    WithArguments::<CallBuiltin_Lambda>(arguments, count, CallBuiltin_Lambda { function, builtin })
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltin_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

pub trait Call: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_2: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_3: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_4: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_5: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_6: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_7: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_8: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node;
}

pub trait Call_9: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node;
}

pub trait Call_10: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node;
}

pub trait Call_11: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>) -> *mut Node;
}

#[cfg(feature = "builtins")]
impl Call for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_2f2f(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_2 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_fb25(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_3 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_0519(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_4 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_0cf5(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

#[cfg(feature = "builtins")]
impl Call_5 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_1791(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_6 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_0b74(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_7 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_c6fc(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_8 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_f3fb(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_9 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_a563(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_10 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_11 for CallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) -> *mut Node {
        CallBuiltin_Lambda::call_TNode_Object(this, args)
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn CallBuiltinVoid(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<CallBuiltinVoid_Lambda>(arguments, count, CallBuiltinVoid_Lambda { function, builtin });
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinVoid_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

pub trait Call_12: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    );
}

pub trait Call_13: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    );
}

pub trait Call_14: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    );
}

pub trait Call_15: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    );
}

pub trait Call_16: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    );
}

pub trait Call_17: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    );
}

pub trait Call_18: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    );
}

pub trait Call_19: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    );
}

pub trait Call_20: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>);
}

pub trait Call_21: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>);
}

pub trait Call_22: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>);
}

#[cfg(feature = "builtins")]
impl Call_12 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_e1ea(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_13 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_fe80(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_14 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_951a(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_15 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_cb03(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_16 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_8647(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_17 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_609f(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_18 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_e3c8(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_19 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CallBuiltinVoid_Lambda::call_TNode_Object_ad9b(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_20 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) {
        CallBuiltinVoid_Lambda::call_TNode_Object_09cc(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_21 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CallBuiltinVoid_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_22 for CallBuiltinVoid_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) { CallBuiltinVoid_Lambda::call_TNode_Object(this, args) }
}

#[cfg(feature = "builtins")]
pub unsafe fn TailCallBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<TailCallBuiltin_Lambda>(arguments, count, TailCallBuiltin_Lambda { function, builtin });
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallBuiltin_Lambda {
    pub function: *mut Function,
    pub builtin: Builtin,
}

#[cfg(feature = "builtins")]
impl Call_12 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_631e(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_13 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_b861(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_14 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_6b22(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_15 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_b4c0(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_16 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_91c1(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_17 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_8006(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_18 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_2c2f(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_19 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        TailCallBuiltin_Lambda::call_TNode_Object_b3b8(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_20 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) {
        TailCallBuiltin_Lambda::call_TNode_Object_7c7a(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_21 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        TailCallBuiltin_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_22 for TailCallBuiltin_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) { TailCallBuiltin_Lambda::call_TNode_Object(this, args) }
}

#[cfg(feature = "builtins")]
pub unsafe fn TailCallJSBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    let _cmp = cmp_eq_impl_13::<usize, i32>(count, 5);
    rt::check!(_cmp, v8_fatal, c"count == 5");
    CodeAssembler::tail_call_js_builtin(
        function as *mut CodeAssembler,
        builtin,
        As::<Object>(*arguments.add(0)),
        As::<Object>(*arguments.add(1)),
        As::<Object>(*arguments.add(2)),
        As::<Int32T>(*arguments.add(3)),
        As::<JSDispatchHandleT>(*arguments.add(4)),
    );
}

/// `type`: the number that Torque gives the type of the pointer.
#[cfg(feature = "builtins")]
pub unsafe fn CallBuiltinPointer(
    function: *mut Function,
    type_: isize,
    target: *mut Node,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    WithArguments::<CallBuiltinPointer_Lambda>(arguments, count, CallBuiltinPointer_Lambda { function, type_, target })
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointer_Lambda {
    pub function: *mut Function,
    pub type_: isize,
    pub target: *mut Node,
}

#[cfg(feature = "builtins")]
impl Call for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_3d74(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_2 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_5c32(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_3 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_8d3b(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_4 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_f7f9(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_5 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_1f3f(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_6 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_7c19(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_7 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_1918(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_8 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_3f7e(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_9 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_ce2f(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_10 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_11 for CallBuiltinPointer_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) -> *mut Node {
        CallBuiltinPointer_Lambda::call_TNode_Object(this, args)
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn CallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) -> *mut Node {
    WithArguments::<CallRuntime_Lambda>(arguments, count, CallRuntime_Lambda { function, id })
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntime_Lambda {
    pub function: *mut Function,
    pub id: isize,
}

#[cfg(feature = "builtins")]
impl Call for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_1d1b(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_2 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_b936(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_3 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_fb3c(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_4 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_d9aa(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

#[cfg(feature = "builtins")]
impl Call_5 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_b84e(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_6 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_e7a5(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_7 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_24cc(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_8 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_c94e(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_9 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_af4a(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_10 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_11 for CallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) -> *mut Node {
        CallRuntime_Lambda::call_TNode_Object(this, args)
    }
}

#[cfg(feature = "builtins")]
pub unsafe fn TailCallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<TailCallRuntime_Lambda>(arguments, count, TailCallRuntime_Lambda { function, id });
}

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallRuntime_Lambda {
    pub function: *mut Function,
    pub id: isize,
}

#[cfg(feature = "builtins")]
impl Call_12 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
        args_11: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_83bf(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_13 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
        args_10: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_543c(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_14 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
        args_9: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_1e51(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_15 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_c9ba(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

#[cfg(feature = "builtins")]
impl Call_16 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_c88c(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

#[cfg(feature = "builtins")]
impl Call_17 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_ba01(this, args, args_2, args_3, args_4, args_5, args_6)
    }
}

#[cfg(feature = "builtins")]
impl Call_18 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_309c(this, args, args_2, args_3, args_4, args_5)
    }
}

#[cfg(feature = "builtins")]
impl Call_19 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        TailCallRuntime_Lambda::call_TNode_Object_2f5b(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "builtins")]
impl Call_20 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) {
        TailCallRuntime_Lambda::call_TNode_Object_a162(this, args, args_2, args_3)
    }
}

#[cfg(feature = "builtins")]
impl Call_21 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        TailCallRuntime_Lambda::call_TNode_Object_TNode_Object(this, args, args_2)
    }
}

#[cfg(feature = "builtins")]
impl Call_22 for TailCallRuntime_Lambda {
    #[inline(always)]
    unsafe fn call(this: *const Self, args: TNode<Object>) { TailCallRuntime_Lambda::call_TNode_Object(this, args) }
}

#[cfg(feature = "builtins")]
pub unsafe fn Projection(function: *mut Function, index: isize, pair: *mut Node) -> *mut Node {
    Function::Projection(function, index as i32, pair)
}

#[cfg(feature = "builtins")]
pub unsafe fn Return(function: *mut Function, values: *const *mut Node, count: usize) {
    let assembler = Function::raw_assembler(function);
    match count {
        1 => {
            RawMachineAssembler::return_(assembler, *values.add(0));
            return;
        }
        2 => {
            RawMachineAssembler::return_with_v2(assembler, *values.add(0), *values.add(1));
            return;
        }
        3 => {
            RawMachineAssembler::return_with_v2_and_v3(assembler, *values.add(0), *values.add(1), *values.add(2));
            return;
        }
        _ => {}
    }
    unreachable!()
}

// Constants.

/// Constants.
#[cfg(feature = "builtins")]
pub unsafe fn SmiConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::smi_constant_i32(function as *mut CodeAssembler, value as i32).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn NumberConstant(function: *mut Function, value: f64) -> *mut Node {
    CodeAssembler::number_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn StringConstant(function: *mut Function, value: *const i8) -> *mut Node {
    CodeAssembler::string_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn IntPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int_ptr_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn UintPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint_ptr_constant(function as *mut CodeAssembler, value as usize).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn Int32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int32_constant(function as *mut CodeAssembler, value as i32).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn Uint32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint32_constant(function as *mut CodeAssembler, value as u32).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn Int64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int64_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn Uint64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint64_constant(function as *mut CodeAssembler, value as usize).to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn BoolConstant(function: *mut Function, value: bool) -> *mut Node {
    CodeAssembler::bool_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

// Bit fields. These are the functions of CodeStubAssembler that take a
// base::BitField, for one that the program doesn't know.

/// Bit fields of `size` bits at `shift`, in a word of 32 bits or of a pointer's
/// size. The field has the size that its value has as a node of its own.
#[cfg(feature = "builtins")]
pub unsafe fn DecodeWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::decode_word32_with_shift(
        function as *mut CodeStubAssembler,
        As::<Word32T>(word),
        shift as u32,
        Mask_u32(shift, size),
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn DecodeWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::decode_word_with_shift(
        function as *mut CodeStubAssembler,
        As::<WordT>(word),
        shift as u32,
        Mask_usize(shift, size),
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn DecodeWord32FromWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::truncate_int_ptr_to_int32(
        function as *mut CodeStubAssembler,
        As::<IntPtrT>(DecodeWord(function, shift, size, word)),
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn DecodeWordFromWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    DecodeWord(
        function,
        shift,
        size,
        CodeAssembler::change_uint32_to_word(function as *mut CodeAssembler, As::<Word32T>(word)).to_node_ptr(),
    )
}

#[cfg(feature = "builtins")]
pub unsafe fn UpdateWord32(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::update_word32_u32(
        function as *mut CodeStubAssembler,
        As::<Word32T>(word),
        As::<Uint32T>(value),
        shift as u32,
        Mask_u32(shift, size),
        starts_as_zero,
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn UpdateWord(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::update_word_u32(
        function as *mut CodeStubAssembler,
        As::<WordT>(word),
        As::<UintPtrT>(value),
        shift as u32,
        Mask_usize(shift, size),
        starts_as_zero,
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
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
        CodeAssembler::change_uint32_to_word(
            function as *mut CodeAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(As::<Uint32T>(value)),
        )
        .to_node_ptr(),
        starts_as_zero,
    )
}

#[cfg(feature = "builtins")]
pub unsafe fn UpdateWordInWord32(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    CodeStubAssembler::truncate_int_ptr_to_int32(
        function as *mut CodeStubAssembler,
        As::<IntPtrT>(UpdateWord(
            function,
            shift,
            size,
            CodeAssembler::change_uint32_to_word(function as *mut CodeAssembler, As::<Word32T>(word)).to_node_ptr(),
            value,
            starts_as_zero,
        )),
    )
    .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn BitcastSmiToWord(function: *mut Function, smi: *mut Node) -> *mut Node {
    CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(function as *mut CodeAssembler, As::<UnionObject>(smi))
        .to_node_ptr()
}

#[cfg(feature = "builtins")]
pub unsafe fn BitcastWordToSmi(function: *mut Function, word: *mut Node) -> *mut Node {
    CodeAssembler::bitcast_word_to_tagged_signed(function as *mut CodeAssembler, As::<WordT>(word)).to_node_ptr()
}

// Stops.

/// Stops.
#[cfg(feature = "builtins")]
pub unsafe fn Unreachable(function: *mut Function) { CodeAssembler::unreachable(function as *mut CodeAssembler); }

#[cfg(feature = "builtins")]
pub unsafe fn DebugBreak(function: *mut Function) { CodeAssembler::debug_break(function as *mut CodeAssembler); }

#[cfg(feature = "builtins")]
pub unsafe fn PrintError(function: *mut Function, message: *const i8) {
    CodeStubAssembler::print_err_str(function as *mut CodeStubAssembler, message);
}

#[cfg(feature = "builtins")]
pub unsafe fn FailAssert(function: *mut Function, message: *const i8, file: *const i8, line: isize) {
    rt::object!(
        stack = VectorStrPairAllocatorI32::construct_copy_vector_6(CodeAssembler::get_macro_source_position_stack(
            function as *const CodeAssembler
        ))
    );
    VectorStrPairAllocatorI32::push_back_move_move(stack, pair::<*const i8, i32>::with_u1(file, line as i32));
    CodeStubAssembler::fail_assert(
        function as *mut CodeStubAssembler,
        message,
        stack,
        initializer_list::<PairObjectTNodeStr>::new(),
    );
}

#[cfg(feature = "builtins")]
pub unsafe fn SetSourcePosition(function: *mut Function, file: *const i8, line: isize) {
    CodeAssembler::set_source_position(function as *mut CodeAssembler, file, line as i32);
}
