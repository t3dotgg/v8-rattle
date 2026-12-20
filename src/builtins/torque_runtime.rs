// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/torque-runtime.cc, src/builtins/torque-runtime.h

use crate::include::v8_maybe::Destroy;
use crate::lib::functional::{Destroy_2, __policy_func, __policy_storage, function_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    ConstructWithHeapMut, ConstructWithIsolateGroup, allocator, make_unique_7, make_unique_8,
    make_unique_code_assembler,
};
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBlock, VectorCodeAssemblerLabel, VectorHandler, VectorStrPairI32, vector};
use crate::src::base::logging::{cmp_eq_impl_i32_lhs, unreachable, v8_fatal};
use crate::src::builtins::builtins::{Builtin, Builtins, example_builtin_for_torque_function_pointer_type};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, FrameArgumentsArgcType};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, JSDispatchHandleT, RawPtrT, TNode, Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerParameterizedLabelBase, CodeAssemblerState, CodeAssemblerVariable,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSAny, UnionHeapObject};
use crate::src::runtime::runtime::FunctionId;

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

impl LazyFunction<Smi> {
    #[inline]
    pub unsafe fn new(function: *mut function_2<TNode<Smi>>) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: function_2::<TNode<Smi>>::new_move(function),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        function_2::<TNode<Smi>>::call(&raw const (*(self_ as *const Self)).function_).to_node_ptr()
    }
}

impl LazyFunction<JSAny> {
    #[inline]
    pub unsafe fn new(function: *mut function_2<TNode<JSAny>>) -> Self {
        Self {
            base: LazyNode { run: Some(Self::Run) },
            function_: function_2::<TNode<JSAny>>::new_move(function),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        function_2::<TNode<JSAny>>::call(&raw const (*(self_ as *const Self)).function_).to_node_ptr()
    }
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

rt::forward!(Block as ConstructWithHeapMut<CodeAssembler, usize, CodeAssemblerLabelType>: construct(this: *mut Self, p1: *mut CodeAssembler, p2: usize, p3: CodeAssemblerLabelType) = Self::ctor);
rt::forward!(Block as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dtor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handler {
    pub base: CodeAssemblerExceptionHandlerLabel,
}

impl Handler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabelType) {
        CodeAssemblerExceptionHandlerLabel::construct(this as *mut CodeAssemblerExceptionHandlerLabel, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssemblerExceptionHandlerLabel::destroy(this as *mut CodeAssemblerExceptionHandlerLabel);
    }
}

rt::forward!(Handler as ConstructWithIsolateGroup<CodeAssembler, CodeAssemblerLabelType>: construct(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabelType) = Self::ctor);
rt::forward!(Handler as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dtor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub base: CodeStubAssembler,
    pub blocks: VectorBlock,
    pub labels: VectorCodeAssemblerLabel,
    pub handlers: VectorHandler,
    pub arguments: optional<CodeStubArguments>,
    pub is_macro_: bool,
}

impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, is_macro: bool) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).blocks = VectorBlock::new();
        (*this).labels = VectorCodeAssemblerLabel::new();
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
        VectorHandler::destroy_5(&raw mut (*this).handlers);
        VectorCodeAssemblerLabel::destroy_5(&raw mut (*this).labels);
        VectorBlock::destroy_5(&raw mut (*this).blocks);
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
            handler as *mut CodeAssemblerExceptionHandlerLabel,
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

pub unsafe fn ToVector(ret: *mut vector<*mut Node, allocator<*mut Node>>, nodes: *const *mut Node, count: usize) {
    *ret = vector::<*mut Node, allocator<*mut Node>>::with_first_first::<*const *mut Node, *const *mut Node>(
        nodes,
        nodes.add(count),
    );
}

/// Calls `f` with the context and the other arguments, each on its own, as
/// CodeAssembler's templates have them.
pub unsafe fn WithArguments<F: Copy>(nodes: *const *mut Node, count: usize, f: F) -> *mut Node
where
    F: Call
        + CallWithArgs
        + CallWith2Args
        + CallWith3Args
        + CallWith4Args
        + CallWith5Args
        + CallWith6Args
        + CallWith7Args
        + CallWith8Args
        + CallWith9Args
        + CallWith10Args,
{
    let context = As::<Object>(*nodes.add(0));
    let n = move |i: usize| As::<Object>(*nodes.add(i));
    match count.wrapping_sub(1) {
        0 => return <F as Call>::call(&raw const f, context),
        1 => return <F as CallWithArgs>::call(&raw const f, context, n(1)),
        2 => return <F as CallWith2Args>::call(&raw const f, context, n(1), n(2)),
        3 => return <F as CallWith3Args>::call(&raw const f, context, n(1), n(2), n(3)),
        4 => return <F as CallWith4Args>::call(&raw const f, context, n(1), n(2), n(3), n(4)),
        5 => return <F as CallWith5Args>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5)),
        6 => return <F as CallWith6Args>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6)),
        7 => return <F as CallWith7Args>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6), n(7)),
        8 => return <F as CallWith8Args>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8)),
        9 => {
            return <F as CallWith9Args>::call(
                &raw const f,
                context,
                n(1),
                n(2),
                n(3),
                n(4),
                n(5),
                n(6),
                n(7),
                n(8),
                n(9),
            );
        }
        10 => {
            return <F as CallWith10Args>::call(
                &raw const f,
                context,
                n(1),
                n(2),
                n(3),
                n(4),
                n(5),
                n(6),
                n(7),
                n(8),
                n(9),
                n(10),
            );
        }
        _ => {}
    }
    unreachable!()
}

pub unsafe fn WithArguments_2<F: Copy>(nodes: *const *mut Node, count: usize, f: F)
where
    F: Call_2
        + CallWithArgs_2
        + CallWith2Args_2
        + CallWith3Args_2
        + CallWith4Args_2
        + CallWith5Args_2
        + CallWith6Args_2
        + CallWith7Args_2
        + CallWith8Args_2
        + CallWith9Args_2
        + CallWith10Args_2,
{
    let context = As::<Object>(*nodes.add(0));
    let n = move |i: usize| As::<Object>(*nodes.add(i));
    match count.wrapping_sub(1) {
        0 => {
            <F as Call_2>::call(&raw const f, context);
            return;
        }
        1 => {
            <F as CallWithArgs_2>::call(&raw const f, context, n(1));
            return;
        }
        2 => {
            <F as CallWith2Args_2>::call(&raw const f, context, n(1), n(2));
            return;
        }
        3 => {
            <F as CallWith3Args_2>::call(&raw const f, context, n(1), n(2), n(3));
            return;
        }
        4 => {
            <F as CallWith4Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4));
            return;
        }
        5 => {
            <F as CallWith5Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5));
            return;
        }
        6 => {
            <F as CallWith6Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6));
            return;
        }
        7 => {
            <F as CallWith7Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6), n(7));
            return;
        }
        8 => {
            <F as CallWith8Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8));
            return;
        }
        9 => {
            <F as CallWith9Args_2>::call(&raw const f, context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), n(9));
            return;
        }
        10 => {
            <F as CallWith10Args_2>::call(
                &raw const f,
                context,
                n(1),
                n(2),
                n(3),
                n(4),
                n(5),
                n(6),
                n(7),
                n(8),
                n(9),
                n(10),
            );
            return;
        }
        _ => {}
    }
    unreachable!()
}

pub trait CallWith10Args: Sized {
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

pub trait CallWith9Args: Sized {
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

pub trait CallWith8Args: Sized {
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

pub trait CallWith7Args: Sized {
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

pub trait CallWith6Args: Sized {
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

pub trait CallWith5Args: Sized {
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

pub trait CallWith4Args: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node;
}

pub trait CallWith3Args: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node;
}

pub trait CallWith2Args: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node;
}

pub trait CallWithArgs: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node;
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>) -> *mut Node;
}

pub trait CallWith10Args_2: Sized {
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

pub trait CallWith9Args_2: Sized {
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

pub trait CallWith8Args_2: Sized {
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

pub trait CallWith7Args_2: Sized {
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

pub trait CallWith6Args_2: Sized {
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

pub trait CallWith5Args_2: Sized {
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

pub trait CallWith4Args_2: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    );
}

pub trait CallWith3Args_2: Sized {
    unsafe fn call(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    );
}

pub trait CallWith2Args_2: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>);
}

pub trait CallWithArgs_2: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>);
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, args: TNode<Object>);
}

pub unsafe fn Mask_u32(shift: isize, size: isize) -> u32 {
    (1usize.wrapping_shl(size as u32).wrapping_sub(1) as u32).wrapping_shl(shift as u32)
}

pub unsafe fn Mask_usize(shift: isize, size: isize) -> usize {
    1usize.wrapping_shl(size as u32).wrapping_sub(1).wrapping_shl(shift as u32)
}

/// `is_macro`: source positions in it don't count for the caller.
pub unsafe fn Begin(state: *mut CodeAssemblerState, is_macro: bool) -> *mut Function {
    let p = rt::operator_new(size_of::<Function>()) as *mut Function;
    Function::ctor(p, state, is_macro);
    p
}

pub unsafe fn End(function: *mut Function) {
    if !function.is_null() {
        Function::dtor(function);
        rt::operator_delete(function as *mut rt::c_void);
    }
}

/// What comes before the code of a builtin.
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
pub unsafe fn NewBlock(function: *mut Function, phi_count: usize, is_deferred: bool) -> *mut Block {
    VectorBlock::push_back(
        &raw mut (*function).blocks,
        &mut rt::scoped(make_unique_8::<CodeAssembler, usize, CodeAssemblerLabelType, Block>(
            function as *mut CodeAssembler,
            phi_count,
            if is_deferred { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred },
        ))
        .0,
    );
    (*VectorBlock::back_mut(&raw mut (*function).blocks)).get()
}

pub unsafe fn Goto(function: *mut Function, block: *mut Block, values: *const *mut Node, count: usize) {
    {
        rt::temp!(t, vector<*mut Node, allocator<*mut Node>>);
        ToVector(t.p(), values, count);
        CodeAssemblerParameterizedLabelBase::add_inputs(block as *mut CodeAssemblerParameterizedLabelBase, t.live());
    }
    CodeAssembler::goto(
        function as *mut CodeAssembler,
        CodeAssemblerParameterizedLabelBase::plain_label(block as *mut CodeAssemblerParameterizedLabelBase),
    );
}

/// Sets the phis that have values on all ways.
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
    rt::scoped!(vector<MachineRepresentation, allocator<MachineRepresentation>>, all = vector::<MachineRepresentation, allocator<MachineRepresentation>>::new());
    for i in 0..count {
        vector::<MachineRepresentation, allocator<MachineRepresentation>>::push_back_move_3(
            &raw mut all,
            FromRust(*representations.add(i)),
        );
    }
    let nodes = CodeAssemblerParameterizedLabelBase::create_phis(
        block as *mut CodeAssemblerParameterizedLabelBase,
        &mut rt::scoped(vector::<MachineRepresentation, allocator<MachineRepresentation>>::new_move(&raw mut all)).0,
    );
    for i in 0..count {
        if !(*vector::<*mut Node, allocator<*mut Node>>::index(nodes, i)).is_null() {
            *phis.add(i) = *vector::<*mut Node, allocator<*mut Node>>::index(nodes, i);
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
        rt::temp!(t, vector<*mut Node, allocator<*mut Node>>);
        ToVector(t.p(), true_values, true_count);
        CodeAssemblerParameterizedLabelBase::add_inputs(if_true as *mut CodeAssemblerParameterizedLabelBase, t.live());
    }
    {
        rt::temp!(t, vector<*mut Node, allocator<*mut Node>>);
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

pub unsafe fn NewLabel(function: *mut Function) -> *mut CodeAssemblerLabel {
    VectorCodeAssemblerLabel::push_back(
        &raw mut (*function).labels,
        &mut rt::scoped(make_unique_code_assembler::<CodeAssemblerLabel>(
            function as *mut CodeAssembler,
            CodeAssemblerLabelType::NonDeferred,
        ))
        .0,
    );
    (*VectorCodeAssemblerLabel::back_mut(&raw mut (*function).labels)).get()
}

pub unsafe fn GotoLabel(function: *mut Function, label: *mut CodeAssemblerLabel) {
    CodeAssembler::goto(function as *mut CodeAssembler, label);
}

pub unsafe fn BindLabel(function: *mut Function, label: *mut CodeAssemblerLabel) -> bool {
    if !CodeAssemblerLabel::is_used(label) {
        return false;
    }
    CodeStubAssembler::bind(function as *mut CodeStubAssembler, label);
    true
}

// Variables.

/// The representation of a variable or a phi is the index in Rust's `Rep`.
pub unsafe fn NewVariable(function: *mut Function, representation: u8) -> *mut CodeAssemblerVariable {
    Function::NewVariable(function, FromRust(representation))
}

pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) { Function::DeleteVariable(variable); }

pub unsafe fn GetValue(variable: *mut CodeAssemblerVariable) -> *mut Node { CodeAssemblerVariable::value(variable) }

pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) { Function::SetValue(variable, value); }

// Exceptions.

/// Exceptions of the calls between Push and Pop go to the handler.
pub unsafe fn NewHandler(function: *mut Function) -> *mut Handler {
    VectorHandler::push_back(
        &raw mut (*function).handlers,
        &mut rt::scoped(make_unique_7::<CodeAssembler, CodeAssemblerLabelType, Handler>(
            function as *mut CodeAssembler,
            CodeAssemblerLabelType::Deferred,
        ))
        .0,
    );
    (*VectorHandler::back_mut(&raw mut (*function).handlers)).get()
}

pub unsafe fn PushHandler(function: *mut Function, handler: *mut Handler) { Function::PushHandler(function, handler); }

pub unsafe fn PopHandler(function: *mut Function) { Function::PopHandler(function); }

pub unsafe fn IsHandlerUsed(handler: *mut Handler) -> bool {
    CodeAssemblerParameterizedLabelBase::is_used(handler as *const CodeAssemblerParameterizedLabelBase)
}

pub unsafe fn BindHandler(function: *mut Function, handler: *mut Handler) -> *mut Node {
    let mut exception = TNode::<JSAny>::new();
    CodeStubAssembler::bind_code_assembler_exception_handler_label(
        function as *mut CodeStubAssembler,
        handler as *mut CodeAssemblerExceptionHandlerLabel,
        &raw mut exception,
    );
    exception.to_node_ptr()
}

// Parameters.

/// Parameters.
pub unsafe fn Parameter(function: *mut Function, index: isize) -> *mut Node {
    Function::UntypedParameter(function, index as i32)
}

pub unsafe fn JSContext(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::get_js_call_context_param_index(Function::JSParameterCount(function)))
}

pub unsafe fn JSNewTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(
        function,
        Linkage::get_js_call_new_target_param_index(Function::JSParameterCount(function)),
    )
}

pub unsafe fn JSTarget(function: *mut Function) -> *mut Node {
    Function::UntypedParameter(function, Linkage::JS_CALL_CLOSURE_PARAM_INDEX)
}

pub unsafe fn JSReceiver(function: *mut Function) -> *mut Node { Function::UntypedParameter(function, 0) }

/// For a builtin with any number of arguments: the nodes of Torque's struct
/// Arguments. The other two are for such a builtin only.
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

pub unsafe fn GetArgumentsReceiver(function: *mut Function) -> *mut Node {
    CodeStubArguments::get_receiver(optional::<CodeStubArguments>::arrow_mut(&raw mut (*function).arguments))
        .to_node_ptr()
}

pub unsafe fn PopAndReturn(function: *mut Function, value: *mut Node) {
    CodeStubArguments::pop_and_return(
        optional::<CodeStubArguments>::arrow_mut(&raw mut (*function).arguments),
        As::<JSAny>(value),
    );
}

// Calls.

/// Calls. The first argument is the context, or no node.
pub unsafe fn CallBuiltin(
    function: *mut Function,
    builtin: Builtin,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    WithArguments::<CallBuiltin_Lambda>(arguments, count, CallBuiltin_Lambda { function, builtin })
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
        CodeAssembler::call_builtin_object_object_object(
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb25(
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
        CodeAssembler::call_builtin_object_object_object_2(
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0519(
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
        CodeAssembler::call_builtin_object_object_builtin(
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0cf5(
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
        CodeAssembler::call_builtin_object_builtin(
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1791(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_t_node_object::<Object, Object, Object, Object>(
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_0b74(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_t_node::<Object, Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c6fc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_builtin::<Object, Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f3fb(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_t_node_object::<Object, Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a563(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin::<Object, Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_object::<Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_builtin_2((*this).function as *mut CodeAssembler, (*this).builtin, args).to_node_ptr()
    }
}

rt::forward!(CallBuiltin_Lambda as CallWith10Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) -> *mut Node = Self::call_TNode_Object_2f2f);
rt::forward!(CallBuiltin_Lambda as CallWith9Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) -> *mut Node = Self::call_TNode_Object_fb25);
rt::forward!(CallBuiltin_Lambda as CallWith8Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) -> *mut Node = Self::call_TNode_Object_0519);
rt::forward!(CallBuiltin_Lambda as CallWith7Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) -> *mut Node = Self::call_TNode_Object_0cf5);
rt::forward!(CallBuiltin_Lambda as CallWith6Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) -> *mut Node = Self::call_TNode_Object_1791);
rt::forward!(CallBuiltin_Lambda as CallWith5Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) -> *mut Node = Self::call_TNode_Object_0b74);
rt::forward!(CallBuiltin_Lambda as CallWith4Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) -> *mut Node = Self::call_TNode_Object_c6fc);
rt::forward!(CallBuiltin_Lambda as CallWith3Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) -> *mut Node = Self::call_TNode_Object_f3fb);
rt::forward!(CallBuiltin_Lambda as CallWith2Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node = Self::call_TNode_Object_a563);
rt::forward!(CallBuiltin_Lambda as CallWithArgs: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node = Self::call_TNode_Object_TNode_Object);
rt::forward!(CallBuiltin_Lambda as Call: call(this: *const Self, args: TNode<Object>) -> *mut Node = Self::call_TNode_Object);

pub unsafe fn CallBuiltinVoid(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<CallBuiltinVoid_Lambda>(arguments, count, CallBuiltinVoid_Lambda { function, builtin });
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
        CodeAssembler::call_builtin_void_object_object_object(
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
        CodeAssembler::call_builtin_void_object_object_object_2(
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
        CodeAssembler::call_builtin_void_object_object_builtin(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_3(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_4(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object_object_5(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_builtin(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_object_object(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::call_builtin_void_builtin(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::call_builtin_void_object((*this).function as *mut CodeAssembler, (*this).builtin, args, args_2);
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::call_builtin_void((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

rt::forward!(CallBuiltinVoid_Lambda as CallWith10Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) = Self::call_TNode_Object_e1ea);
rt::forward!(CallBuiltinVoid_Lambda as CallWith9Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) = Self::call_TNode_Object_fe80);
rt::forward!(CallBuiltinVoid_Lambda as CallWith8Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) = Self::call_TNode_Object_951a);
rt::forward!(CallBuiltinVoid_Lambda as CallWith7Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) = Self::call_TNode_Object_cb03);
rt::forward!(CallBuiltinVoid_Lambda as CallWith6Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) = Self::call_TNode_Object_8647);
rt::forward!(CallBuiltinVoid_Lambda as CallWith5Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) = Self::call_TNode_Object_609f);
rt::forward!(CallBuiltinVoid_Lambda as CallWith4Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) = Self::call_TNode_Object_e3c8);
rt::forward!(CallBuiltinVoid_Lambda as CallWith3Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) = Self::call_TNode_Object_ad9b);
rt::forward!(CallBuiltinVoid_Lambda as CallWith2Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) = Self::call_TNode_Object_09cc);
rt::forward!(CallBuiltinVoid_Lambda as CallWithArgs_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) = Self::call_TNode_Object_TNode_Object);
rt::forward!(CallBuiltinVoid_Lambda as Call_2: call(this: *const Self, args: TNode<Object>) = Self::call_TNode_Object);

pub unsafe fn TailCallBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<TailCallBuiltin_Lambda>(arguments, count, TailCallBuiltin_Lambda { function, builtin });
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
        CodeAssembler::tail_call_builtin_object_object_object(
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
        CodeAssembler::tail_call_builtin_object_object_object_2(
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
        CodeAssembler::tail_call_builtin_object_object_builtin(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_object_builtin(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_builtin::<Object, Object, Object, Object, Object>(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_object::<Object, Object, Object, Object, Object>(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin::<Object, Object, Object, Object>(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Object, Object>(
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::tail_call_builtin_builtin::<Object, Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::tail_call_builtin_object::<Object>(
            (*this).function as *mut CodeAssembler,
            (*this).builtin,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::tail_call_builtin_2((*this).function as *mut CodeAssembler, (*this).builtin, args);
    }
}

rt::forward!(TailCallBuiltin_Lambda as CallWith10Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) = Self::call_TNode_Object_631e);
rt::forward!(TailCallBuiltin_Lambda as CallWith9Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) = Self::call_TNode_Object_b861);
rt::forward!(TailCallBuiltin_Lambda as CallWith8Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) = Self::call_TNode_Object_6b22);
rt::forward!(TailCallBuiltin_Lambda as CallWith7Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) = Self::call_TNode_Object_b4c0);
rt::forward!(TailCallBuiltin_Lambda as CallWith6Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) = Self::call_TNode_Object_91c1);
rt::forward!(TailCallBuiltin_Lambda as CallWith5Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) = Self::call_TNode_Object_8006);
rt::forward!(TailCallBuiltin_Lambda as CallWith4Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) = Self::call_TNode_Object_2c2f);
rt::forward!(TailCallBuiltin_Lambda as CallWith3Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) = Self::call_TNode_Object_b3b8);
rt::forward!(TailCallBuiltin_Lambda as CallWith2Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) = Self::call_TNode_Object_7c7a);
rt::forward!(TailCallBuiltin_Lambda as CallWithArgs_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) = Self::call_TNode_Object_TNode_Object);
rt::forward!(TailCallBuiltin_Lambda as Call_2: call(this: *const Self, args: TNode<Object>) = Self::call_TNode_Object);

pub unsafe fn TailCallJSBuiltin(function: *mut Function, builtin: Builtin, arguments: *const *mut Node, count: usize) {
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(count, 5);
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
pub unsafe fn CallBuiltinPointer(
    function: *mut Function,
    type_: isize,
    target: *mut Node,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    WithArguments::<CallBuiltinPointer_Lambda>(arguments, count, CallBuiltinPointer_Lambda { function, type_, target })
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
        CodeAssembler::call_builtin_pointer_object_object_object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_5c32(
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
        CodeAssembler::call_builtin_pointer_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_8d3b(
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
        CodeAssembler::call_builtin_pointer_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f7f9(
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
        CodeAssembler::call_builtin_pointer_object_object_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1f3f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_object_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_7c19(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_1918(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_3f7e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_call_interface_descriptor(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ce2f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_smi(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_builtin_pointer_object(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_builtin_pointer(
            (*this).function as *mut CodeAssembler,
            &Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                (*this).type_ as usize,
            )),
            As::<Smi>((*this).target),
            args,
        )
        .to_node_ptr()
    }
}

rt::forward!(CallBuiltinPointer_Lambda as CallWith10Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) -> *mut Node = Self::call_TNode_Object_3d74);
rt::forward!(CallBuiltinPointer_Lambda as CallWith9Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) -> *mut Node = Self::call_TNode_Object_5c32);
rt::forward!(CallBuiltinPointer_Lambda as CallWith8Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) -> *mut Node = Self::call_TNode_Object_8d3b);
rt::forward!(CallBuiltinPointer_Lambda as CallWith7Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) -> *mut Node = Self::call_TNode_Object_f7f9);
rt::forward!(CallBuiltinPointer_Lambda as CallWith6Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) -> *mut Node = Self::call_TNode_Object_1f3f);
rt::forward!(CallBuiltinPointer_Lambda as CallWith5Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) -> *mut Node = Self::call_TNode_Object_7c19);
rt::forward!(CallBuiltinPointer_Lambda as CallWith4Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) -> *mut Node = Self::call_TNode_Object_1918);
rt::forward!(CallBuiltinPointer_Lambda as CallWith3Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) -> *mut Node = Self::call_TNode_Object_3f7e);
rt::forward!(CallBuiltinPointer_Lambda as CallWith2Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node = Self::call_TNode_Object_ce2f);
rt::forward!(CallBuiltinPointer_Lambda as CallWithArgs: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node = Self::call_TNode_Object_TNode_Object);
rt::forward!(CallBuiltinPointer_Lambda as Call: call(this: *const Self, args: TNode<Object>) -> *mut Node = Self::call_TNode_Object);

pub unsafe fn CallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) -> *mut Node {
    WithArguments::<CallRuntime_Lambda>(arguments, count, CallRuntime_Lambda { function, id })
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
        CodeAssembler::call_runtime_object_object_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b936(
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
        CodeAssembler::call_runtime_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_fb3c(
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
        CodeAssembler::call_runtime_function_id_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_d9aa(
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
        CodeAssembler::call_runtime_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_b84e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_e7a5(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_object_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_24cc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_function_id_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c94e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_af4a(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_function_id_3::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
        )
        .to_node_ptr()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        CodeAssembler::call_runtime::<Object>(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
        )
        .to_node_ptr()
    }
}

rt::forward!(CallRuntime_Lambda as CallWith10Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) -> *mut Node = Self::call_TNode_Object_1d1b);
rt::forward!(CallRuntime_Lambda as CallWith9Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) -> *mut Node = Self::call_TNode_Object_b936);
rt::forward!(CallRuntime_Lambda as CallWith8Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) -> *mut Node = Self::call_TNode_Object_fb3c);
rt::forward!(CallRuntime_Lambda as CallWith7Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) -> *mut Node = Self::call_TNode_Object_d9aa);
rt::forward!(CallRuntime_Lambda as CallWith6Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) -> *mut Node = Self::call_TNode_Object_b84e);
rt::forward!(CallRuntime_Lambda as CallWith5Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) -> *mut Node = Self::call_TNode_Object_e7a5);
rt::forward!(CallRuntime_Lambda as CallWith4Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) -> *mut Node = Self::call_TNode_Object_24cc);
rt::forward!(CallRuntime_Lambda as CallWith3Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) -> *mut Node = Self::call_TNode_Object_c94e);
rt::forward!(CallRuntime_Lambda as CallWith2Args: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) -> *mut Node = Self::call_TNode_Object_af4a);
rt::forward!(CallRuntime_Lambda as CallWithArgs: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) -> *mut Node = Self::call_TNode_Object_TNode_Object);
rt::forward!(CallRuntime_Lambda as Call: call(this: *const Self, args: TNode<Object>) -> *mut Node = Self::call_TNode_Object);

pub unsafe fn TailCallRuntime(function: *mut Function, id: isize, arguments: *const *mut Node, count: usize) {
    WithArguments_2::<TailCallRuntime_Lambda>(arguments, count, TailCallRuntime_Lambda { function, id });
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
        CodeAssembler::tail_call_runtime_object_object_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        CodeAssembler::tail_call_runtime_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        CodeAssembler::tail_call_runtime_object_function_id_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
        args_8: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_function_id(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_3(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
        args_5: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_object_4(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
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
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_object_object_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a162(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        CodeAssembler::tail_call_runtime_function_id_object(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        CodeAssembler::tail_call_runtime_object_function_id_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        CodeAssembler::tail_call_runtime_2(
            (*this).function as *mut CodeAssembler,
            FunctionId::from_raw((*this).id as i32),
            args,
        );
    }
}

rt::forward!(TailCallRuntime_Lambda as CallWith10Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>, args_11: TNode<Object>) = Self::call_TNode_Object_83bf);
rt::forward!(TailCallRuntime_Lambda as CallWith9Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>, args_10: TNode<Object>) = Self::call_TNode_Object_543c);
rt::forward!(TailCallRuntime_Lambda as CallWith8Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>, args_9: TNode<Object>) = Self::call_TNode_Object_1e51);
rt::forward!(TailCallRuntime_Lambda as CallWith7Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>, args_8: TNode<Object>) = Self::call_TNode_Object_c9ba);
rt::forward!(TailCallRuntime_Lambda as CallWith6Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>, args_7: TNode<Object>) = Self::call_TNode_Object_c88c);
rt::forward!(TailCallRuntime_Lambda as CallWith5Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>, args_6: TNode<Object>) = Self::call_TNode_Object_ba01);
rt::forward!(TailCallRuntime_Lambda as CallWith4Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>, args_5: TNode<Object>) = Self::call_TNode_Object_309c);
rt::forward!(TailCallRuntime_Lambda as CallWith3Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>, args_4: TNode<Object>) = Self::call_TNode_Object_2f5b);
rt::forward!(TailCallRuntime_Lambda as CallWith2Args_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>, args_3: TNode<Object>) = Self::call_TNode_Object_a162);
rt::forward!(TailCallRuntime_Lambda as CallWithArgs_2: call(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) = Self::call_TNode_Object_TNode_Object);
rt::forward!(TailCallRuntime_Lambda as Call_2: call(this: *const Self, args: TNode<Object>) = Self::call_TNode_Object);

pub unsafe fn Projection(function: *mut Function, index: isize, pair: *mut Node) -> *mut Node {
    Function::Projection(function, index as i32, pair)
}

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
pub unsafe fn SmiConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::smi_constant_i32(function as *mut CodeAssembler, value as i32).to_node_ptr()
}

pub unsafe fn NumberConstant(function: *mut Function, value: f64) -> *mut Node {
    CodeAssembler::number_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

pub unsafe fn StringConstant(function: *mut Function, value: *const i8) -> *mut Node {
    CodeAssembler::string_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

pub unsafe fn IntPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int_ptr_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

pub unsafe fn UintPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint_ptr_constant(function as *mut CodeAssembler, value as usize).to_node_ptr()
}

pub unsafe fn Int32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int32_constant(function as *mut CodeAssembler, value as i32).to_node_ptr()
}

pub unsafe fn Uint32Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint32_constant(function as *mut CodeAssembler, value as u32).to_node_ptr()
}

pub unsafe fn Int64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::int64_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

pub unsafe fn Uint64Constant(function: *mut Function, value: isize) -> *mut Node {
    CodeAssembler::uint64_constant(function as *mut CodeAssembler, value as usize).to_node_ptr()
}

pub unsafe fn BoolConstant(function: *mut Function, value: bool) -> *mut Node {
    CodeAssembler::bool_constant(function as *mut CodeAssembler, value).to_node_ptr()
}

// Bit fields. These are the functions of CodeStubAssembler that take a
// base::BitField, for one that the program doesn't know.

/// Bit fields of `size` bits at `shift`, in a word of 32 bits or of a pointer's
/// size. The field has the size that its value has as a node of its own.
pub unsafe fn DecodeWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::decode_word32_with_shift(
        function as *mut CodeStubAssembler,
        As::<Word32T>(word),
        shift as u32,
        Mask_u32(shift, size),
    )
    .to_node_ptr()
}

pub unsafe fn DecodeWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::decode_word_with_shift(
        function as *mut CodeStubAssembler,
        As::<WordT>(word),
        shift as u32,
        Mask_usize(shift, size),
    )
    .to_node_ptr()
}

pub unsafe fn DecodeWord32FromWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    CodeStubAssembler::truncate_int_ptr_to_int32(
        function as *mut CodeStubAssembler,
        As::<IntPtrT>(DecodeWord(function, shift, size, word)),
    )
    .to_node_ptr()
}

pub unsafe fn DecodeWordFromWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    DecodeWord(
        function,
        shift,
        size,
        CodeAssembler::change_uint32_to_word(function as *mut CodeAssembler, As::<Word32T>(word)).to_node_ptr(),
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

pub unsafe fn BitcastSmiToWord(function: *mut Function, smi: *mut Node) -> *mut Node {
    CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
        function as *mut CodeAssembler,
        As::<UnionHeapObject>(smi),
    )
    .to_node_ptr()
}

pub unsafe fn BitcastWordToSmi(function: *mut Function, word: *mut Node) -> *mut Node {
    CodeAssembler::bitcast_word_to_tagged_signed(function as *mut CodeAssembler, As::<WordT>(word)).to_node_ptr()
}

// Stops.

/// Stops.
pub unsafe fn Unreachable(function: *mut Function) { CodeAssembler::unreachable(function as *mut CodeAssembler); }

pub unsafe fn DebugBreak(function: *mut Function) { CodeAssembler::debug_break(function as *mut CodeAssembler); }

pub unsafe fn PrintError(function: *mut Function, message: *const i8) {
    CodeStubAssembler::print_err_str(function as *mut CodeStubAssembler, message);
}

pub unsafe fn FailAssert(function: *mut Function, message: *const i8, file: *const i8, line: isize) {
    rt::scoped!(
        VectorStrPairI32,
        stack = VectorStrPairI32::new_copy_vector_4(CodeAssembler::get_macro_source_position_stack(
            function as *const CodeAssembler
        ))
    );
    VectorStrPairI32::push_back_move(&raw mut stack, pair::<*const i8, i32>::with_u1(file, line as i32));
    CodeStubAssembler::fail_assert(
        function as *mut CodeStubAssembler,
        message,
        &raw const stack,
        initializer_list::<pair<TNode<Object>, *const i8>>::new(),
    );
}

pub unsafe fn SetSourcePosition(function: *mut Function, file: *const i8, line: isize) {
    CodeAssembler::set_source_position(function as *mut CodeAssembler, file, line as i32);
}
