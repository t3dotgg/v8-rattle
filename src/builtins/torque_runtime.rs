// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/torque-runtime.cc, src/builtins/torque-runtime.h

use std::marker::PhantomData;
use crate::lib::memory;
use crate::lib::functional::{Destroy_3, __policy_func, __policy_storage, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_3;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorBlock, VectorCodeAssemblerLabel, VectorHandler, VectorStrPairI32, vector};
use crate::src::base::logging::{check_eq_3, unreachable};
use crate::src::builtins::builtins::{Builtin, Builtins, example_builtin_for_torque_function_pointer_type};
use crate::src::builtins::copies::lib::memory::{make_unique_block, make_unique_code_assembler_label, make_unique_handler};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, FrameArgumentsArgcType};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{Int32T, RawPtrT, TNode, Word32T};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerParameterizedLabelBase, CodeAssemblerState, CodeAssemblerVariable,
};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::node::Node;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Ptr, Text as _};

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
    pub function_: function_3<TNode<T>>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] LazyFunction<T>, base: LazyNode);

impl<T: Copy> LazyFunction<T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3,
    {
        let this = Ptr::new(this);
        this.function_.destroy();
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const LazyNode {
        let this = Ptr::new(this);
        this.raw() as *const LazyNode
    }
}

impl LazyFunction<Smi> {
    #[inline]
    pub unsafe fn new(function: *mut function_3<TNode<Smi>>) -> Self {
        let function = Ptr::new(function);
        Self { base: LazyNode { run: Some(Self::Run) }, function_: function_3::new_move(function), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        let self_ = Ptr::new(self_);
        self_.cast::<Self>().function_.call().to_node_ptr().raw()
    }
}

impl LazyFunction<JSAny> {
    #[inline]
    pub unsafe fn new(function: *mut function_3<TNode<JSAny>>) -> Self {
        let function = Ptr::new(function);
        Self { base: LazyNode { run: Some(Self::Run) }, function_: function_3::new_move(function), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn Run(self_: *const LazyNode) -> *mut Node {
        let self_ = Ptr::new(self_);
        self_.cast::<Self>().function_.call().to_node_ptr().raw()
    }
}

impl<T: Copy> rt::Destroy for LazyFunction<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>>: Destroy_3,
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

rt::derives!(Block, base: CodeAssemblerParameterizedLabelBase);

impl Block {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: usize, p3: CodeAssemblerLabelType) {
        let this = Ptr::new(this);
        let p1 = Ptr::new(p1);
        CodeAssemblerParameterizedLabelBase::construct(&*this, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let this = Ptr::new(this);
        CodeAssemblerParameterizedLabelBase::destroy(&*this);
    }
}

rt::forward!(Block as memory::Destroy_3: destroy(this: *mut Self) = Self::dtor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handler {
    pub base: CodeAssemblerExceptionHandlerLabel,
}

rt::derives!(Handler, base: CodeAssemblerExceptionHandlerLabel);

impl Handler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut CodeAssembler, p2: CodeAssemblerLabelType) {
        let this = Ptr::new(this);
        let p1 = Ptr::new(p1);
        CodeAssemblerExceptionHandlerLabel::construct(&*this, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let this = Ptr::new(this);
        CodeAssemblerExceptionHandlerLabel::destroy(&*this);
    }
}

rt::forward!(Handler as memory::Destroy_3: destroy(this: *mut Self) = Self::dtor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub base: CodeStubAssembler,
    pub blocks: VectorBlock,
    pub labels: VectorCodeAssemblerLabel,
    pub handlers: VectorHandler,
    pub arguments: optional_3<CodeStubArguments>,
    pub is_macro_: bool,
}

rt::derives!(Function, base: CodeStubAssembler);

impl Function {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, is_macro: bool) {
        let this = Ptr::new(this);
        let state = Ptr::new(state);
        CodeStubAssembler::construct(&*this, state);
        this.m().blocks = VectorBlock::new();
        this.m().labels = VectorCodeAssemblerLabel::new();
        this.m().handlers = VectorHandler::new();
        this.m().arguments = optional_3::<CodeStubArguments>::new();
        this.m().is_macro_ = is_macro;
        if this.is_macro_ {
            this.push_source_position();
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let this = Ptr::new(this);
        if this.is_macro_ {
            this.pop_source_position();
        }
        this.handlers.destroy_6();
        this.labels.destroy_2();
        this.blocks.destroy_6();
        CodeStubAssembler::destroy(&*this);
    }

    /// CodeAssembler and its parts let only this class do these.
    #[inline]
    pub unsafe fn raw_assembler(this: *mut Self) -> *mut RawMachineAssembler {
        let this = Ptr::new(this);
        CodeAssembler::raw_assembler(&*this).raw()
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, index: i32, pair: *mut Node) -> *mut Node {
        let this = Ptr::new(this);
        let pair = Ptr::new(pair);
        CodeAssembler::projection_i32(&*this, index, pair).raw()
    }

    #[inline]
    pub unsafe fn PushHandler(this: *mut Self, handler: *mut Handler) {
        let this = Ptr::new(this);
        let handler = Ptr::new(handler);
        this.state().push_exception_handler(handler.cast());
    }

    #[inline]
    pub unsafe fn PopHandler(this: *mut Self) {
        let this = Ptr::new(this);
        this.state().pop_exception_handler();
    }

    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, representation: MachineRepresentation) -> *mut CodeAssemblerVariable {
        let this = Ptr::new(this);
        let p = rt::operator_new(size_of::<CodeAssemblerVariable>()).cast::<CodeAssemblerVariable>();
        p.construct(this.cast(), representation);
        p.raw()
    }

    #[inline]
    pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) {
        let variable = Ptr::new(variable);
        if !variable.is_null() {
            variable.destroy();
            rt::operator_delete(variable.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) {
        let variable = Ptr::new(variable);
        let value = Ptr::new(value);
        variable.bind(value);
    }

    #[inline]
    pub unsafe fn JSParameterCount(this: *mut Self) -> i32 {
        let this = Ptr::new(this);
        (*Self::raw_assembler(this.raw())).call_descriptor().js_parameter_count() as i32
    }

    #[inline]
    pub unsafe fn UntypedParameter(this: *mut Self, index: i32) -> *mut Node {
        let this = Ptr::new(this);
        this.unchecked_parameter::<Object>(index).to_node_ptr().raw()
    }
}

pub unsafe fn As<T: Copy>(node: *mut Node) -> TNode<T> {
    let node = Ptr::new(node);
    TNode::unchecked_cast(node)
}

pub unsafe fn FromRust(representation: u8) -> MachineRepresentation {
    // The order of Rust's `Rep`.
    *FromRust_kRepresentations.p().cast::<MachineRepresentation>().offset(representation as isize)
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

pub unsafe fn ToVector(ret: *mut vector<Ptr<Node>, allocator<Ptr<Node>>>, nodes: *const *mut Node, count: usize) {
    let ret = Ptr::new(ret);
    let nodes = Ptr::new(nodes as *mut Ptr<Node>);
    *ret.m() = vector::with_first_first(nodes, nodes.add(count));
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
    let nodes = Ptr::new(nodes as *mut Ptr<Node>);
    let context = As::<Object>((*nodes.add(0)).raw());
    let n = move |i: usize| As::<Object>((*nodes.add(i)).raw());
    match count.wrapping_sub(1) {
        0 => return <F as Call>::call(f.p().raw(), context),
        1 => return <F as CallWithArgs>::call(f.p().raw(), context, n(1)),
        2 => return <F as CallWith2Args>::call(f.p().raw(), context, n(1), n(2)),
        3 => return <F as CallWith3Args>::call(f.p().raw(), context, n(1), n(2), n(3)),
        4 => return <F as CallWith4Args>::call(f.p().raw(), context, n(1), n(2), n(3), n(4)),
        5 => return <F as CallWith5Args>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5)),
        6 => return <F as CallWith6Args>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6)),
        7 => return <F as CallWith7Args>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6), n(7)),
        8 => return <F as CallWith8Args>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8)),
        9 => {
            return <F as CallWith9Args>::call(
                f.p().raw(),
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
                f.p().raw(),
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
    let nodes = Ptr::new(nodes as *mut Ptr<Node>);
    let context = As::<Object>((*nodes.add(0)).raw());
    let n = move |i: usize| As::<Object>((*nodes.add(i)).raw());
    match count.wrapping_sub(1) {
        0 => {
            <F as Call_2>::call(f.p().raw(), context);
            return;
        }
        1 => {
            <F as CallWithArgs_2>::call(f.p().raw(), context, n(1));
            return;
        }
        2 => {
            <F as CallWith2Args_2>::call(f.p().raw(), context, n(1), n(2));
            return;
        }
        3 => {
            <F as CallWith3Args_2>::call(f.p().raw(), context, n(1), n(2), n(3));
            return;
        }
        4 => {
            <F as CallWith4Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4));
            return;
        }
        5 => {
            <F as CallWith5Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5));
            return;
        }
        6 => {
            <F as CallWith6Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6));
            return;
        }
        7 => {
            <F as CallWith7Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6), n(7));
            return;
        }
        8 => {
            <F as CallWith8Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8));
            return;
        }
        9 => {
            <F as CallWith9Args_2>::call(f.p().raw(), context, n(1), n(2), n(3), n(4), n(5), n(6), n(7), n(8), n(9));
            return;
        }
        10 => {
            <F as CallWith10Args_2>::call(
                f.p().raw(),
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
    let state = Ptr::new(state);
    let p = rt::operator_new(size_of::<Function>()).cast::<Function>();
    Function::ctor(p.raw(), state.raw(), is_macro);
    p.raw()
}

pub unsafe fn End(function: *mut Function) {
    let function = Ptr::new(function);
    if !function.is_null() {
        Function::dtor(function.raw());
        rt::operator_delete(function.cast::<rt::c_void>());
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
    let state = Ptr::new(state);
    let name = Ptr::new(name);
    let file = Ptr::new(file);
    state.set_initial_debug_information(name, file, line as i32);
    rt::object!(t = CodeStubAssembler::construct(state));
    t.emit_builtin_prolog(builtin);
}

// Labels.

/// Labels. `Bind..` does nothing if nobody jumps there, and says so.
pub unsafe fn NewBlock(function: *mut Function, phi_count: usize, is_deferred: bool) -> *mut Block {
    let function = Ptr::new(function);
    function.blocks.push_back(Ptr::to(
        &mut rt::scoped(make_unique_block(
            function.raw() as *mut CodeAssembler,
            phi_count,
            if is_deferred { CodeAssemblerLabelType::Deferred } else { CodeAssemblerLabelType::NonDeferred },
        ))
        .0,
    ));
    function.blocks.back_mut().get().raw()
}

pub unsafe fn Goto(function: *mut Function, block: *mut Block, values: *const *mut Node, count: usize) {
    let function = Ptr::new(function);
    let block = Ptr::new(block);
    let values = Ptr::new(values as *mut Ptr<Node>);
    {
        rt::temp!(t, vector<Ptr<Node>, allocator<Ptr<Node>>>);
        block.add_inputs({
            ToVector(t.p().raw(), values.raw() as *const *mut Node, count);
            t.live()
        });
    }
    function.goto(block.plain_label());
}

/// Sets the phis that have values on all ways.
pub unsafe fn Bind(
    function: *mut Function,
    block: *mut Block,
    representations: *const u8,
    phis: *mut *mut Node,
    count: usize,
) -> bool {
    let function = Ptr::new(function);
    let block = Ptr::new(block);
    let representations = Ptr::new(representations);
    let phis = Ptr::new(phis as *mut Ptr<Node>);
    if !block.is_used() {
        return false;
    }
    function.bind(block.plain_label());
    rt::scoped!(vector<MachineRepresentation, allocator<MachineRepresentation>>, all = vector::<MachineRepresentation, allocator<MachineRepresentation>>::new());
    for i in 0..count {
        all.push_back_move(FromRust(*representations.add(i)));
    }
    let nodes = block.create_phis(Ptr::to(&mut rt::scoped(vector::new_move(all.p())).0));
    for i in 0..count {
        if !(*nodes.index(i)).is_null() {
            *phis.add(i).m() = *nodes.index(i);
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
    let function = Ptr::new(function);
    let condition = Ptr::new(condition);
    let if_true = Ptr::new(if_true);
    let true_values = Ptr::new(true_values as *mut Ptr<Node>);
    let if_false = Ptr::new(if_false);
    let false_values = Ptr::new(false_values as *mut Ptr<Node>);
    {
        rt::temp!(t, vector<Ptr<Node>, allocator<Ptr<Node>>>);
        if_true.add_inputs({
            ToVector(t.p().raw(), true_values.raw() as *const *mut Node, true_count);
            t.live()
        });
    }
    {
        rt::temp!(t, vector<Ptr<Node>, allocator<Ptr<Node>>>);
        if_false.add_inputs({
            ToVector(t.p().raw(), false_values.raw() as *const *mut Node, false_count);
            t.live()
        });
    }
    function.branch_integral_t(
        TNode::from_t_node(As(condition.raw())),
        if_true.plain_label(),
        if_false.plain_label(),
        BranchHint::None,
    );
}

pub unsafe fn NewLabel(function: *mut Function) -> *mut CodeAssemblerLabel {
    let function = Ptr::new(function);
    function.labels.push_back(Ptr::to(
        &mut rt::scoped(make_unique_code_assembler_label(function.cast(), CodeAssemblerLabelType::NonDeferred)).0,
    ));
    function.labels.back_mut().get().raw()
}

pub unsafe fn GotoLabel(function: *mut Function, label: *mut CodeAssemblerLabel) {
    let function = Ptr::new(function);
    let label = Ptr::new(label);
    function.goto(label);
}

pub unsafe fn BindLabel(function: *mut Function, label: *mut CodeAssemblerLabel) -> bool {
    let function = Ptr::new(function);
    let label = Ptr::new(label);
    if !label.is_used() {
        return false;
    }
    function.bind(label);
    true
}

// Variables.

/// The representation of a variable or a phi is the index in Rust's `Rep`.
pub unsafe fn NewVariable(function: *mut Function, representation: u8) -> *mut CodeAssemblerVariable {
    let function = Ptr::new(function);
    Function::NewVariable(function.raw(), FromRust(representation))
}

pub unsafe fn DeleteVariable(variable: *mut CodeAssemblerVariable) {
    let variable = Ptr::new(variable);
    Function::DeleteVariable(variable.raw());
}

pub unsafe fn GetValue(variable: *mut CodeAssemblerVariable) -> *mut Node {
    let variable = Ptr::new(variable);
    variable.value().raw()
}

pub unsafe fn SetValue(variable: *mut CodeAssemblerVariable, value: *mut Node) {
    let variable = Ptr::new(variable);
    let value = Ptr::new(value);
    Function::SetValue(variable.raw(), value.raw());
}

// Exceptions.

/// Exceptions of the calls between Push and Pop go to the handler.
pub unsafe fn NewHandler(function: *mut Function) -> *mut Handler {
    let function = Ptr::new(function);
    function.handlers.push_back(Ptr::to(
        &mut rt::scoped(make_unique_handler(function.raw() as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)).0,
    ));
    function.handlers.back_mut().get().raw()
}

pub unsafe fn PushHandler(function: *mut Function, handler: *mut Handler) {
    let function = Ptr::new(function);
    let handler = Ptr::new(handler);
    Function::PushHandler(function.raw(), handler.raw());
}

pub unsafe fn PopHandler(function: *mut Function) {
    let function = Ptr::new(function);
    Function::PopHandler(function.raw());
}

pub unsafe fn IsHandlerUsed(handler: *mut Handler) -> bool {
    let handler = Ptr::new(handler);
    handler.is_used()
}

pub unsafe fn BindHandler(function: *mut Function, handler: *mut Handler) -> *mut Node {
    let function = Ptr::new(function);
    let handler = Ptr::new(handler);
    let mut exception = TNode::<JSAny>::new();
    function.bind_code_assembler_exception_handler_label(handler.cast(), exception.p());
    exception.to_node_ptr().raw()
}

// Parameters.

/// Parameters.
pub unsafe fn Parameter(function: *mut Function, index: isize) -> *mut Node {
    let function = Ptr::new(function);
    Function::UntypedParameter(function.raw(), index as i32)
}

pub unsafe fn JSContext(function: *mut Function) -> *mut Node {
    let function = Ptr::new(function);
    Function::UntypedParameter(
        function.raw(),
        Linkage::get_js_call_context_param_index(Function::JSParameterCount(function.raw())),
    )
}

pub unsafe fn JSNewTarget(function: *mut Function) -> *mut Node {
    let function = Ptr::new(function);
    Function::UntypedParameter(
        function.raw(),
        Linkage::get_js_call_new_target_param_index(Function::JSParameterCount(function.raw())),
    )
}

pub unsafe fn JSTarget(function: *mut Function) -> *mut Node {
    let function = Ptr::new(function);
    Function::UntypedParameter(function.raw(), Linkage::JS_CALL_CLOSURE_PARAM_INDEX)
}

pub unsafe fn JSReceiver(function: *mut Function) -> *mut Node {
    let function = Ptr::new(function);
    Function::UntypedParameter(function.raw(), 0)
}

/// For a builtin with any number of arguments: the nodes of Torque's struct
/// Arguments. The other two are for such a builtin only.
pub unsafe fn GetArguments(mut function: *mut Function, arguments: *mut *mut Node) {
    let mut function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    let argc = function.unchecked_parameter::<Word32T>(Linkage::get_js_call_arg_count_param_index(
        Function::JSParameterCount(function.raw()),
    ));
    let length = function
        .change_int32_to_int_ptr(TNode::from_t_node_int32_t(function.unchecked_cast_t_node::<Int32T, Word32T>(argc)));
    let frame = function.unchecked_cast_t_node::<RawPtrT, RawPtrT>(function.load_frame_pointer());
    let mut torque_arguments =
        function.get_frame_arguments(frame, length, FrameArgumentsArgcType::CountIncludesReceiver);
    function.arguments.emplace_torque_struct_arguments(function.p(), torque_arguments.p());
    *arguments.add(0).m() = torque_arguments.frame.to_node_ptr();
    *arguments.add(1).m() = torque_arguments.base.to_node_ptr();
    *arguments.add(2).m() = torque_arguments.length.to_node_ptr();
    *arguments.add(3).m() = torque_arguments.actual_count.to_node_ptr();
}

pub unsafe fn GetArgumentsReceiver(function: *mut Function) -> *mut Node {
    let function = Ptr::new(function);
    function.arguments.arrow_mut_2().get_receiver().to_node_ptr().raw()
}

pub unsafe fn PopAndReturn(function: *mut Function, value: *mut Node) {
    let function = Ptr::new(function);
    let value = Ptr::new(value);
    function.arguments.arrow_mut_2().pop_and_return(As(value.raw()));
}

// Calls.

/// Calls. The first argument is the context, or no node.
pub unsafe fn CallBuiltin(
    function: *mut Function,
    builtin: Builtin,
    arguments: *const *mut Node,
    count: usize,
) -> *mut Node {
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments::<CallBuiltin_Lambda>(
        arguments.raw() as *const *mut Node,
        count,
        CallBuiltin_Lambda { function, builtin },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltin_Lambda {
    pub function: Ptr<Function>,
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_10_args(
                this.builtin,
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_9_args(
                this.builtin,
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_8_args(
                this.builtin,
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_7_args(this.builtin, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin::<Object, Object, Object, Object>(
                this.builtin,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_5_args::<Object, Object, Object, Object, Object, Object>(
                this.builtin,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_4_args::<Object, Object, Object, Object, Object>(
                this.builtin,
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            )
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_f3fb(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_3_args::<Object, Object, Object, Object>(this.builtin, args, args_2, args_3, args_4)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a563(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_with_2_args::<Object, Object, Object>(this.builtin, args, args_2, args_3)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function.call_builtin_with_arg::<Object, Object>(this.builtin, args, args_2).to_node_ptr().raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        let this = Ptr::new(this);
        this.function.call_builtin_builtin(this.builtin, args).to_node_ptr().raw()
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
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments_2(arguments.raw() as *const *mut Node, count, CallBuiltinVoid_Lambda { function, builtin });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinVoid_Lambda {
    pub function: Ptr<Function>,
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_10_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_9_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_8_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_7_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_6_args(this.builtin, args, args_2, args_3, args_4, args_5, args_6, args_7);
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_5_args(this.builtin, args, args_2, args_3, args_4, args_5, args_6);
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
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_4_args(this.builtin, args, args_2, args_3, args_4, args_5);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ad9b(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) {
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_3_args(this.builtin, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_09cc(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_2_args(this.builtin, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.call_builtin_void_with_arg(this.builtin, args, args_2);
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.call_builtin_void(this.builtin, args);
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
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments_2(arguments.raw() as *const *mut Node, count, TailCallBuiltin_Lambda { function, builtin });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallBuiltin_Lambda {
    pub function: Ptr<Function>,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_10_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_9_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_8_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_7_args(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin::<Object, Object, Object, Object, Object>(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_5_args::<Object, Object, Object, Object, Object>(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_4_args::<Object, Object, Object, Object>(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_3_args::<Object, Object, Object>(
            this.builtin,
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
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_2_args::<Object, Object>(this.builtin, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.tail_call_builtin_with_arg::<Object>(this.builtin, args, args_2);
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.tail_call_builtin_builtin(this.builtin, args);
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
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    check_eq_3!(count, 5, c"count == 5");
    function.tail_call_js_builtin(
        builtin,
        As((*arguments.add(0)).raw()),
        As((*arguments.add(1)).raw()),
        As((*arguments.add(2)).raw()),
        As((*arguments.add(3)).raw()),
        As((*arguments.add(4)).raw()),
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
    let function = Ptr::new(function);
    let target = Ptr::new(target);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments::<CallBuiltinPointer_Lambda>(
        arguments.raw() as *const *mut Node,
        count,
        CallBuiltinPointer_Lambda { function, type_, target },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallBuiltinPointer_Lambda {
    pub function: Ptr<Function>,
    pub type_: isize,
    pub target: Ptr<Node>,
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_10_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_9_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_8_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_7_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_6_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_5_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_4_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            )
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_3f7e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_3_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
                args_3,
                args_4,
            )
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_ce2f(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_2_args(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
                args_3,
            )
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer_with_arg(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
                args_2,
            )
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_builtin_pointer(
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(example_builtin_for_torque_function_pointer_type(
                    this.type_ as usize,
                ))),
                As(this.target.raw()),
                args,
            )
            .to_node_ptr()
            .raw()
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
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments::<CallRuntime_Lambda>(arguments.raw() as *const *mut Node, count, CallRuntime_Lambda { function, id })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntime_Lambda {
    pub function: Ptr<Function>,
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_10_args(
                FunctionId::from_raw(this.id as i32),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_9_args(
                FunctionId::from_raw(this.id as i32),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_8_args(
                FunctionId::from_raw(this.id as i32),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_7_args(
                FunctionId::from_raw(this.id as i32),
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
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_6_args(
                FunctionId::from_raw(this.id as i32),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_5_args(
                FunctionId::from_raw(this.id as i32),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
            )
            .to_node_ptr()
            .raw()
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
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_4_args(FunctionId::from_raw(this.id as i32), args, args_2, args_3, args_4, args_5)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_c94e(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
        args_4: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_3_args(FunctionId::from_raw(this.id as i32), args, args_2, args_3, args_4)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_af4a(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_2_args::<Object>(FunctionId::from_raw(this.id as i32), args, args_2, args_3)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) -> *mut Node {
        let this = Ptr::new(this);
        this.function
            .call_runtime_with_arg::<Object>(FunctionId::from_raw(this.id as i32), args, args_2)
            .to_node_ptr()
            .raw()
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) -> *mut Node {
        let this = Ptr::new(this);
        this.function.call_runtime::<Object>(FunctionId::from_raw(this.id as i32), args).to_node_ptr().raw()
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
    let function = Ptr::new(function);
    let arguments = Ptr::new(arguments as *mut Ptr<Node>);
    WithArguments_2(arguments.raw() as *const *mut Node, count, TailCallRuntime_Lambda { function, id });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TailCallRuntime_Lambda {
    pub function: Ptr<Function>,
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_10_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_9_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_8_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_7_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_6_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_5_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_4_args(
            FunctionId::from_raw(this.id as i32),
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
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_3_args(FunctionId::from_raw(this.id as i32), args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_a162(
        this: *const Self,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_2_args(FunctionId::from_raw(this.id as i32), args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn call_TNode_Object_TNode_Object(this: *const Self, args: TNode<Object>, args_2: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.tail_call_runtime_with_arg(FunctionId::from_raw(this.id as i32), args, args_2);
    }

    #[inline]
    pub unsafe fn call_TNode_Object(this: *const Self, args: TNode<Object>) {
        let this = Ptr::new(this);
        this.function.tail_call_runtime_2(FunctionId::from_raw(this.id as i32), args);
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
    let function = Ptr::new(function);
    let pair = Ptr::new(pair);
    Function::Projection(function.raw(), index as i32, pair.raw())
}

pub unsafe fn Return(function: *mut Function, values: *const *mut Node, count: usize) {
    let function = Ptr::new(function);
    let values = Ptr::new(values as *mut Ptr<Node>);
    let assembler = Ptr::new(Function::raw_assembler(function.raw()));
    rt::dcheck!(count == assembler.call_descriptor().return_count());
    match count {
        1 => {
            assembler.return_(*values.add(0));
            return;
        }
        2 => {
            assembler.return_with_v2(*values.add(0), *values.add(1));
            return;
        }
        3 => {
            assembler.return_with_v2_and_v3(*values.add(0), *values.add(1), *values.add(2));
            return;
        }
        _ => {}
    }
    unreachable!()
}

// Constants.

/// Constants.
pub unsafe fn SmiConstant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.smi_constant_i32(value as i32).to_node_ptr().raw()
}

pub unsafe fn NumberConstant(function: *mut Function, value: f64) -> *mut Node {
    let function = Ptr::new(function);
    function.number_constant(value).to_node_ptr().raw()
}

pub unsafe fn StringConstant(function: *mut Function, value: *const i8) -> *mut Node {
    let function = Ptr::new(function);
    let value = Ptr::new(value);
    function.string_constant(value).to_node_ptr().raw()
}

pub unsafe fn IntPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.int_ptr_constant(value).to_node_ptr().raw()
}

pub unsafe fn UintPtrConstant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.uint_ptr_constant(value as usize).to_node_ptr().raw()
}

pub unsafe fn Int32Constant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.int32_constant(value as i32).to_node_ptr().raw()
}

pub unsafe fn Uint32Constant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.uint32_constant(value as u32).to_node_ptr().raw()
}

pub unsafe fn Int64Constant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.int64_constant(value).to_node_ptr().raw()
}

pub unsafe fn Uint64Constant(function: *mut Function, value: isize) -> *mut Node {
    let function = Ptr::new(function);
    function.uint64_constant(value as usize).to_node_ptr().raw()
}

pub unsafe fn BoolConstant(function: *mut Function, value: bool) -> *mut Node {
    let function = Ptr::new(function);
    function.bool_constant(value).to_node_ptr().raw()
}

// Bit fields. These are the functions of CodeStubAssembler that take a
// base::BitField, for one that the program doesn't know.

/// Bit fields of `size` bits at `shift`, in a word of 32 bits or of a pointer's
/// size. The field has the size that its value has as a node of its own.
pub unsafe fn DecodeWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    function.decode_word32_with_shift(As(word.raw()), shift as u32, Mask_u32(shift, size)).to_node_ptr().raw()
}

pub unsafe fn DecodeWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    function.decode_word_with_shift(As(word.raw()), shift as u32, Mask_usize(shift, size)).to_node_ptr().raw()
}

pub unsafe fn DecodeWord32FromWord(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    function.truncate_int_ptr_to_int32(As(DecodeWord(function.raw(), shift, size, word.raw()))).to_node_ptr().raw()
}

pub unsafe fn DecodeWordFromWord32(function: *mut Function, shift: isize, size: isize, word: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    DecodeWord(function.raw(), shift, size, function.change_uint32_to_word(As(word.raw())).to_node_ptr().raw())
}

pub unsafe fn UpdateWord32(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    let value = Ptr::new(value);
    function
        .update_word32_u32(As(word.raw()), As(value.raw()), shift as u32, Mask_u32(shift, size), starts_as_zero)
        .to_node_ptr()
        .raw()
}

pub unsafe fn UpdateWord(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    let value = Ptr::new(value);
    function
        .update_word_u32(As(word.raw()), As(value.raw()), shift as u32, Mask_usize(shift, size), starts_as_zero)
        .to_node_ptr()
        .raw()
}

pub unsafe fn UpdateWord32InWord(
    function: *mut Function,
    shift: isize,
    size: isize,
    word: *mut Node,
    value: *mut Node,
    starts_as_zero: bool,
) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    let value = Ptr::new(value);
    UpdateWord(
        function.raw(),
        shift,
        size,
        word.raw(),
        function.change_uint32_to_word(TNode::from_t_node_uint32_t(As(value.raw()))).to_node_ptr().raw(),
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
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    let value = Ptr::new(value);
    function
        .truncate_int_ptr_to_int32(As(UpdateWord(
            function.raw(),
            shift,
            size,
            function.change_uint32_to_word(As(word.raw())).to_node_ptr().raw(),
            value.raw(),
            starts_as_zero,
        )))
        .to_node_ptr()
        .raw()
}

pub unsafe fn BitcastSmiToWord(function: *mut Function, smi: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let smi = Ptr::new(smi);
    function.bitcast_tagged_to_word_for_tag_and_smi_bits(As(smi.raw())).to_node_ptr().raw()
}

pub unsafe fn BitcastWordToSmi(function: *mut Function, word: *mut Node) -> *mut Node {
    let function = Ptr::new(function);
    let word = Ptr::new(word);
    function.bitcast_word_to_tagged_signed(As(word.raw())).to_node_ptr().raw()
}

// Stops.

/// Stops.
pub unsafe fn Unreachable(function: *mut Function) {
    let function = Ptr::new(function);
    function.unreachable();
}

pub unsafe fn DebugBreak(function: *mut Function) {
    let function = Ptr::new(function);
    function.debug_break();
}

pub unsafe fn PrintError(function: *mut Function, message: *const i8) {
    let function = Ptr::new(function);
    let message = Ptr::new(message);
    function.print_err_str(message);
}

pub unsafe fn FailAssert(function: *mut Function, message: *const i8, file: *const i8, line: isize) {
    let function = Ptr::new(function);
    let message = Ptr::new(message);
    let file = Ptr::new(file);
    rt::scoped!(
        VectorStrPairI32,
        stack = VectorStrPairI32::new_copy_vector_3(function.get_macro_source_position_stack())
    );
    stack.push_back_move(pair::with_u1(file, line as i32));
    function.fail_assert(message, stack.p(), initializer_list::new());
}

pub unsafe fn SetSourcePosition(function: *mut Function, file: *const i8, line: isize) {
    let function = Ptr::new(function);
    let file = Ptr::new(file);
    function.set_source_position(file, line as i32);
}
