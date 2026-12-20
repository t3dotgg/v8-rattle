// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/explicit_truncation_reducer.rs, or alone.

use super::*;

impl ExplicitTruncationReducer {
    #[inline]
    pub unsafe fn reduce_operation_arguments_length(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_arguments_length_op(&raw mut (*this).storage, args, args_2);
        let reps = ArgumentsLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ArgumentsLengthOp>::inputs_mut_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceArgumentsLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ArgumentsLengthOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleArgumentsLengthOpKind,
            ArgumentsLengthOpKind,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ArgumentsLengthOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::ArgumentsLength as u8 },
                ReduceArgumentsLengthContinuationVariableReducer,
                ArgumentsLengthOpKind,
                i32,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary(
        this: *mut Self,
        args: V<BigInt>,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            BigInt,
            BigIntUnaryOpKind,
            BigIntUnaryOp,
            { OperationT::<BigIntUnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BigIntUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BigIntUnaryOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBigIntUnaryContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<BigInt>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, BigIntUnaryOp>::explode_2::<
            ReduceOperationClosureBigIntUnary,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleBigIntUnaryOpKind,
            BigIntUnaryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, BigIntUnaryOp>,
            ReduceOperationClosureBigIntUnary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Word32,
            Word32,
            BitcastWord32PairToFloat64Op,
            { OperationT::<BitcastWord32PairToFloat64Op>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<BitcastWord32PairToFloat64Op>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceBitcastWord32PairToFloat64ContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, BitcastWord32PairToFloat64Op>::explode_2::<
            ReduceOperationClosureBitcastWord32PairToFloat64,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, BitcastWord32PairToFloat64Op>,
            ReduceOperationClosureBitcastWord32PairToFloat64 { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation<T: Copy, Ts3: Copy, Ts4: Copy>(
        this: *mut Self,
        args: V<T>,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts4,
    ) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperationFloat32<T, Ts3, Ts4, V<T>>,
        OperationT<ChangeOp>: MakeShadowyOpIndexChangeOpKind<ChangeOpKind, ChangeOpAssumption, Ts3, Ts4, ChangeOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperationFloat32<T, Ts3, Ts4, V<T>>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ChangeOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<T>, Ts3, Ts4, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::explode_4::<
            ReduceOperationClosure_3<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ChangeOpKind,
            ChangeOpAssumption,
            RegisterRepresentation,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            ReduceOperationClosure_3::<
                { Opcode::Change as u8 },
                ReduceChangeContinuationExplicitTruncationReducer,
                V<T>,
                ChangeOpKind,
                ChangeOpAssumption,
                Ts3,
                Ts4,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt(
        this: *mut Self,
        args: V<Untagged>,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_change_or_deopt_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ChangeOrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceChangeOrDeoptContinuationVariableReducer::new(
                this as *mut SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
            )
            .reduce_untagged(args, args_2, args_3, args_4, args_5)
            .base;
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ChangeOrDeoptOp>::explode_4::<
            ReduceOperationClosureChangeOrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            ChangeOrDeoptOpKind,
            CheckForMinusZeroMode,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ChangeOrDeoptOp>,
            ReduceOperationClosureChangeOrDeopt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_constant<Ts1: Copy>(this: *mut Self, args: ConstantOpKind, args_2: Ts1) -> OpIndex
    where
        *mut SmallVector<usize, 32>: CreateOperation<Ts1>,
        OperationT<ConstantOp>: Make<ConstantOpKind, Ts1, ConstantOp>,
    {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = <*mut SmallVector<usize, 32> as CreateOperation<Ts1>>::create_operation(
            &raw mut (*this).storage,
            args,
            args_2,
        );
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConstantOp>::inputs_mut_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConstantContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Ts1, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2);
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
                ConstantOpKind,
                Ts1,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleConstantOpKind,
            ConstantOpKind,
            ConstantOpStorage,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Constant as u8 },
                ReduceConstantContinuationExplicitTruncationReducer,
                ConstantOpKind,
                Ts1,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive(
        this: *mut Self,
        args: V<Untagged>,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_untagged_to_js_primitive_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertUntaggedToJSPrimitiveOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertUntaggedToJSPrimitiveOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertUntaggedToJSPrimitiveContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Untagged>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, ConvertUntaggedToJSPrimitiveOp>::explode_4::<
            ReduceOperationClosureConvertUntaggedToJSPrimitive,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_4<usize>,
            0,
            1,
            2,
            3,
            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
            RegisterRepresentation,
            ConvertUntaggedToJSPrimitiveOpInputInterpretation,
            CheckForMinusZeroMode,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp>,
            ReduceOperationClosureConvertUntaggedToJSPrimitive { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt(
        this: *mut Self,
        args: V<Word>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_convert_word_to_smi_or_deopt_op(
            &raw mut (*this).storage,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ConvertWordToSmiOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<ConvertWordToSmiOrDeoptOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceConvertWordToSmiOrDeoptContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word>, V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, ConvertWordToSmiOrDeoptOp>::explode_4::<
            ReduceOperationClosureConvertWordToSmiOrDeopt,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            RegisterRepresentation,
            ConvertWordToSmiOrDeoptOpInputInterpretation,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp>,
            ReduceOperationClosureConvertWordToSmiOrDeopt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            EagerFrameState,
            *const DeoptimizeParameters,
            DeoptimizeOp,
            { OperationT::<DeoptimizeOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = DeoptimizeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DeoptimizeOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDeoptimizeContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DeoptimizeOp>::explode_2::<
            ReduceOperationClosureDeoptimize,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            tuple_1<*const DeoptimizeParameters>,
            *const DeoptimizeParameters,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DeoptimizeOp>,
            ReduceOperationClosureDeoptimize { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max(
        this: *mut Self,
        args: V<JSArray>,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            JSArray,
            DoubleArrayMinMaxOpKind,
            DoubleArrayMinMaxOp,
            { OperationT::<DoubleArrayMinMaxOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = DoubleArrayMinMaxOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<DoubleArrayMinMaxOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceDoubleArrayMinMaxContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, DoubleArrayMinMaxOp>::explode_2::<
            ReduceOperationClosureDoubleArrayMinMax,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleDoubleArrayMinMaxOpKind,
            DoubleArrayMinMaxOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, DoubleArrayMinMaxOp>,
            ReduceOperationClosureDoubleArrayMinMax { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Object,
            EnsureWritableFastElementsOp,
            { OperationT::<EnsureWritableFastElementsOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = EnsureWritableFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<EnsureWritableFastElementsOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceEnsureWritableFastElementsContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, EnsureWritableFastElementsOp>::explode_2::<
            ReduceOperationClosureEnsureWritableFastElements,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, EnsureWritableFastElementsOp>,
            ReduceOperationClosureEnsureWritableFastElements { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value(
        this: *mut Self,
        args: V<Float64>,
        args_2: V<Float64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Float64,
            Float64,
            Float64SameValueOp,
            { OperationT::<Float64SameValueOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Float64SameValueOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFloat64SameValueContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Float64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, Float64SameValueOp>::explode_2::<
            ReduceOperationClosureFloat64SameValue,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, Float64SameValueOp>,
            ReduceOperationClosureFloat64SameValue { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_state(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_frame_state_op(&raw mut (*this).storage, args, args_2, args_3);
        let reps = FrameStateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<FrameStateOp>::inputs_mut_3(operation as *mut OperationT<FrameStateOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceFrameStateContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ConstVector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FrameStateOp::explode(
            operation,
            ReduceOperationClosureFrameState { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_goto_op(&raw mut (*this).storage, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<GotoOp>::inputs_mut_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceGotoContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base;
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, GotoOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                *mut Block,
                bool,
            >,
            IdentityMapper,
            OpIndex,
            integer_sequence_0<usize>,
            integer_sequence_2<usize>,
            IdentityMapper,
            1,
            TupleBlock,
            *mut Block,
            bool,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, GotoOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::Goto as u8 },
                ReduceGotoContinuationExplicitTruncationReducer,
                *mut Block,
                bool,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = LoadOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadOp>::inputs_mut_3(operation as *mut OperationT<LoadOp>);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(IdentityMapper);
        LoadOp::explode::<ReduceOperationClosureLoad, IdentityMapper, (), ()>(
            operation,
            ReduceOperationClosureLoad { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<Word64>,
        args_4: V<Word32>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_data_view_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadDataViewElementOp>::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadDataViewElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadDataViewElementOp>::explode_4::<
            ReduceOperationClosureLoadDataViewElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadDataViewElementOp>,
            ReduceOperationClosureLoadDataViewElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_load_external_pointer_op(&raw mut (*this).storage, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadExternalPointerOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadExternalPointerContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, ExternalPointerTag, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, LoadExternalPointerOp>::explode_2::<
            ReduceOperationClosureLoadExternalPointer,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleExternalPointerTagRange,
            CppHeapPointerTagRange,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, LoadExternalPointerOp>,
            ReduceOperationClosureLoadExternalPointer { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index(this: *mut Self, args: V<Object>, args_2: V<Word32>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Word32,
            LoadFieldByIndexOp,
            { OperationT::<LoadFieldByIndexOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadFieldByIndexOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadFieldByIndexContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadFieldByIndexOp>::explode_2::<
            ReduceOperationClosureLoadFieldByIndex,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadFieldByIndexOp>,
            ReduceOperationClosureLoadFieldByIndex { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument(this: *mut Self, args: V<Object>, args_2: V<Word64>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_object::<
            Word64,
            LoadStackArgumentOp,
            { OperationT::<LoadStackArgumentOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadStackArgumentOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadStackArgumentContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadStackArgumentOp>::explode_2::<
            ReduceOperationClosureLoadStackArgument,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadStackArgumentOp>,
            ReduceOperationClosureLoadStackArgument { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Word64>,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_trusted_pointer_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTrustedPointerOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTrustedPointerContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, LoadTrustedPointerOp>::explode_4::<
            ReduceOperationClosureLoadTrustedPointer,
            IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence<usize>,
            1,
            0,
            1,
            2,
            LoadOpKind,
            CppHeapPointerTagRange,
            i32,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, LoadTrustedPointerOp>,
            ReduceOperationClosureLoadTrustedPointer { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<Word64>,
        args_4: V<Word64>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_load_typed_element_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<LoadTypedElementOp>::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceLoadTypedElementContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Object>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, LoadTypedElementOp>::explode_4::<
            ReduceOperationClosureLoadTypedElement,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            tuple_1_5,
            ExternalArrayType,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, LoadTypedElementOp>,
            ReduceOperationClosureLoadTypedElement { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation::<
            MajorGCForCompilerTestingOp,
            { OperationT::<MajorGCForCompilerTestingOp>::OPCODE as u8 },
        >(&raw mut (*this).storage);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<MajorGCForCompilerTestingOp>::inputs_mut_4(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceMajorGCForCompilerTestingContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>();
        }
        let mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::explode_6::<
            ReduceOperationClosureStackBottom<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationVariableReducer,
            >,
            IdentityMapper,
            OpIndex,
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<0, MajorGCForCompilerTestingOp>,
            ReduceOperationClosureStackBottom::<
                { Opcode::MajorGCForCompilerTesting as u8 },
                ReduceMajorGCForCompilerTestingContinuationVariableReducer,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_pending_loop_phi(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize::<
            OpIndex,
            PendingLoopPhiOp,
            { OperationT::<PendingLoopPhiOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = PendingLoopPhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<PendingLoopPhiOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePendingLoopPhiContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PendingLoopPhiOp>::explode_2::<
            ReduceOperationClosureGraphEmitter<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            >,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleRegisterRepresentation,
            RegisterRepresentation,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PendingLoopPhiOp>,
            ReduceOperationClosureGraphEmitter::<
                { Opcode::PendingLoopPhi as u8 },
                ReducePendingLoopPhiContinuationExplicitTruncationReducer,
                OpIndex,
                RegisterRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            EagerFrameState,
            FeedbackSource,
            PrepareForLoopOp,
            { OperationT::<PrepareForLoopOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = PrepareForLoopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<PrepareForLoopOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReducePrepareForLoopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<EagerFrameState>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, PrepareForLoopOp>::explode_2::<
            ReduceOperationClosurePrepareForLoop,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleFeedbackSource,
            FeedbackSource,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, PrepareForLoopOp>,
            ReduceOperationClosurePrepareForLoop { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            FixedArray,
            ModuleTypeIndex,
            RttCanonOp,
            { OperationT::<RttCanonOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = RttCanonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<RttCanonOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceRttCanonContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<FixedArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, RttCanonOp>::explode_2::<
            ReduceOperationClosureRttCanon,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleModuleTypeIndex,
            ModuleTypeIndex,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, RttCanonOp>,
            ReduceOperationClosureRttCanon { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat(this: *mut Self, args: V<Any>, args_2: Simd128SplatOpKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Any,
            Simd128SplatOpKind,
            Simd128SplatOp,
            { OperationT::<Simd128SplatOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128SplatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128SplatOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128SplatContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Any>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), (), (), AssemblerSimplifiedOptimizationReducer, (), (), (), (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128SplatOp>::explode_2::<
            ReduceOperationClosureSimd128Splat,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128SplatOpKind,
            Simd128SplatOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128SplatOp>,
            ReduceOperationClosureSimd128Splat { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128TestOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Simd128,
            Simd128TestOpKind,
            Simd128TestOp,
            { OperationT::<Simd128TestOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128TestOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128TestContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128TestOp>::explode_2::<
            ReduceOperationClosureSimd128Test,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128TestOpKind,
            Simd128TestOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128TestOp>,
            ReduceOperationClosureSimd128Test { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary(
        this: *mut Self,
        args: V<Simd128>,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Simd128,
            Simd128UnaryOpKind,
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<Simd128UnaryOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceSimd128UnaryContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Simd128>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, Simd128UnaryOp>::explode_2::<
            ReduceOperationClosureSimd128Unary,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleSimd128UnaryOpKind,
            Simd128UnaryOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, Simd128UnaryOp>,
            ReduceOperationClosureSimd128Unary { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than(
        this: *mut Self,
        args: V<Word64>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            Word64,
            StackCheckKind,
            StackPointerGreaterThanOp,
            { OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StackPointerGreaterThanOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStackPointerGreaterThanContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StackPointerGreaterThanOp>::explode_2::<
            ReduceOperationClosureStackPointerGreaterThan,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleStackCheckKind,
            StackCheckKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StackPointerGreaterThanOp>,
            ReduceOperationClosureStackPointerGreaterThan { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert(this: *mut Self, args: V<Word32>, args_2: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_3::<
            Word32,
            *const i8,
            StaticAssertOp,
            { OperationT::<StaticAssertOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StaticAssertOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStaticAssertContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, StaticAssertOp>::explode_2::<
            ReduceOperationClosureStaticAssert,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            tuple_1<*const i8>,
            *const i8,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, StaticAssertOp>,
            ReduceOperationClosureStaticAssert { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message(this: *mut Self, args: V<Word64>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            Word64,
            Object,
            StoreMessageOp,
            { OperationT::<StoreMessageOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StoreMessageOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStoreMessageContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word64>, V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StoreMessageOp>::explode_2::<
            ReduceOperationClosureStoreMessage,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StoreMessageOp>,
            ReduceOperationClosureStoreMessage { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at(
        this: *mut Self,
        args: V<String>,
        args_2: V<Word64>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            String,
            Word64,
            StringFromCodePointAtOp,
            { OperationT::<StringFromCodePointAtOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringFromCodePointAtOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringFromCodePointAtContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<Word64>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringFromCodePointAtOp>::explode_2::<
            ReduceOperationClosureStringFromCodePointAt,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringFromCodePointAtOp>,
            ReduceOperationClosureStringFromCodePointAt { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal(
        this: *mut Self,
        args: V<String>,
        args_2: V<String>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_string_or_oddball_strict_equal_op(&raw mut (*this).storage, args, args_2);
        let reps = StringOrOddballStrictEqualOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringOrOddballStrictEqualOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringOrOddballStrictEqualContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, StringOrOddballStrictEqualOp>::explode_2::<
            ReduceOperationClosureStringOrOddballStrictEqual,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, StringOrOddballStrictEqualOp>,
            ReduceOperationClosureStringOrOddballStrictEqual { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: V<String>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOpKind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_string_to_case_intl_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<StringToCaseIntlOp>::inputs_mut_5(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceStringToCaseIntlContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<String>, V<LazyFrameState>, V<Context>, OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, AssemblerSimplifiedOptimizationReducer>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<3, StringToCaseIntlOp>::explode_4::<
            ReduceOperationClosureStringToCaseIntl,
            IdentityMapper,
            OpIndex,
            integer_sequence<usize>,
            integer_sequence_2<usize>,
            1,
            2,
            0,
            1,
            TupleStringToCaseIntlOpKind,
            StringToCaseIntlOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<3, StringToCaseIntlOp>,
            ReduceOperationClosureStringToCaseIntl { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_register_representation::<
            RegisterRepresentation,
            TaggedBitcastOpKind,
            TaggedBitcastOp,
            { OperationT::<TaggedBitcastOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2, args_3, args_4);
        let reps = TaggedBitcastOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TaggedBitcastOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTaggedBitcastContinuationExplicitTruncationReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TaggedBitcastOp>::explode_3::<
            ReduceOperationClosureTaggedBitcast,
            IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence<usize>,
            0,
            1,
            2,
            RegisterRepresentation,
            RegisterRepresentation,
            TaggedBitcastOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TaggedBitcastOp>,
            ReduceOperationClosureTaggedBitcast { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_transition_elements_kind_op(&raw mut (*this).storage, args, args_2);
        let reps = TransitionElementsKindOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TransitionElementsKindOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTransitionElementsKindContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<HeapObject>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TransitionElementsKindOp>::explode_2::<
            ReduceOperationClosureTransitionElementsKind,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleElementsTransition,
            ElementsTransition,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TransitionElementsKindOp>,
            ReduceOperationClosureTransitionElementsKind { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length(
        this: *mut Self,
        args: V<JSTypedArray>,
        args_2: ElementsKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v::<
            JSTypedArray,
            ElementsKind,
            TypedArrayLengthOp,
            { OperationT::<TypedArrayLengthOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = TypedArrayLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<TypedArrayLengthOp>::inputs_mut(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceTypedArrayLengthContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSTypedArray>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<1, TypedArrayLengthOp>::explode_2::<
            ReduceOperationClosureTypedArrayLength,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_1,
            integer_sequence_1,
            IdentityMapper,
            0,
            TupleElementsKind,
            ElementsKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<1, TypedArrayLengthOp>,
            ReduceOperationClosureTypedArrayLength { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get(
        this: *mut Self,
        args: V<JSWeakCollection>,
        args_2: V<Object>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = create_operation_usize_v_2::<
            JSWeakCollection,
            Object,
            WeakCollectionGetOp,
            { OperationT::<WeakCollectionGetOp>::OPCODE as u8 },
        >(&raw mut (*this).storage, args, args_2);
        let reps = WeakCollectionGetOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage);
        let inputs = OperationT::<WeakCollectionGetOp>::inputs_mut_2(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWeakCollectionGetContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<JSWeakCollection>, V<Object>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<2, WeakCollectionGetOp>::explode_2::<
            ReduceOperationClosureWeakCollectionGet,
            *mut IdentityMapper,
            OpIndex,
            integer_sequence_2<usize>,
            integer_sequence_0<usize>,
            IdentityMapper,
            1,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<2, WeakCollectionGetOp>,
            ReduceOperationClosureWeakCollectionGet { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: V<Word32>,
        args_4: V<Word32>,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            create_operation_word32_pair_binop_op(&raw mut (*this).storage, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage);
        let inputs = OperationT::<Word32PairBinopOp>::inputs_mut_6(&raw mut (*operation).base.base);
        let mut has_truncation = false;
        for i in 0..reps.size() {
            if eq(*reps.index(i), MaybeRegisterRepresentation::word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::get(
                    AssemblerSimplifiedOptimizationReducer::input_graph(Self::asm(this)),
                    *inputs.index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && eq((*actual_inputs_rep.index(0)).base, RegisterRepresentation::word64().base)
                {
                    has_truncation = true;
                    *inputs.index(i) = UniformReducerAdapter::<
                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                    >::reduce_change::<
                        OpIndex,
                        RegisterRepresentation,
                        RegisterRepresentation,
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                        AssemblerSimplifiedOptimizationReducer,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
                        GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
                        (),
                        (),
                    >(
                        this as *mut UniformReducerAdapter<
                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                        >,
                        *inputs.index(i),
                        ChangeOpKind::Truncate,
                        ChangeOpAssumption::NoAssumption,
                        RegisterRepresentation::word64(),
                        RegisterRepresentation::word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return ReduceWord32PairBinopContinuationVariableReducer::new(this as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<V<Word32>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, (), (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(IdentityMapper);
        FixedArityOperationT::<4, Word32PairBinopOp>::explode_4::<
            ReduceOperationClosureWord32PairBinop,
            IdentityMapper,
            OpIndex,
            integer_sequence_4<usize>,
            integer_sequence_1,
            1,
            2,
            3,
            0,
            TupleWord32PairBinopOpKind,
            Word32PairBinopOpKind,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            operation as *const FixedArityOperationT<4, Word32PairBinopOp>,
            ReduceOperationClosureWord32PairBinop { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }
}

impl
    ReduceOperationClosureStackBottom<
        { Opcode::MajorGCForCompilerTesting as u8 },
        ReduceMajorGCForCompilerTestingContinuationVariableReducer,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        ReduceMajorGCForCompilerTestingContinuationVariableReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ()>()
    }
}

impl ReduceOperationClosureFrameState {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        ReduceFrameStateContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<Vector<OpIndex>, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3)
    }
}

impl
    ReduceOperationClosureGraphEmitter<
        { Opcode::Goto as u8 },
        ReduceGotoContinuationExplicitTruncationReducer,
        *mut Block,
        bool,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        ReduceGotoContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>, ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>(args, args_2).base
    }
}

impl ReduceOperationClosureLoad {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        ReduceLoadContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ReduceOperationClosureTaggedBitcast {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        ReduceTaggedBitcastContinuationExplicitTruncationReducer::new((*this).this_ as *mut SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>).reduce::<OpIndex, UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(args, args_2, args_3, args_4)
    }
}
