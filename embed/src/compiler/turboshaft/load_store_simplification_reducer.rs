// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/load_store_simplification_reducer.rs, or alone.

use super::*;

impl<Next: Copy> LoadStoreSimplificationReducer<Next> {
    #[inline]
    pub unsafe fn simplify_load_store<T: Copy, U: Copy>(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: WordPtrShiftLeft
            + BitcastHeapObjectToWordPtr
            + IntPtrConstant
            + ReduceIfReachableWordBinop<Word64, V<Word64>>
            + Resolve<Word64, usize>,
    {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            *index = OptionalOpIndex::from_op_index(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordPtrShiftLeft>::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word64, usize>::from_op_index((*index).value()), ConstOrV::<Word32, u32>::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IntPtrConstant>::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), displacement).base);
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordPtrShiftLeft>::word_ptr_shift_left(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word64, usize>::from_op_index((*index).value()), ConstOrV::<Word32, u32>::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            ConstOrV::<Word64, usize>::from_op_index((*index).value()),
                            ConstOrV::<Word64, usize>::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducerDeadCodeEliminationReducer {
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_load::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

impl LoadStoreSimplificationReducerMaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store::<AssemblerBlockInstrumentationReducer, List1>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

impl
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store::<
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            List1ReducerBase,
        >(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_load::<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as assembler::ReduceStore<OpIndex, (), (), ()>: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = LoadStoreSimplificationReducer::<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>>::reduce_store);

pub trait WordPtrShiftLeft: Sized {
    unsafe fn word_ptr_shift_left(
        this: *mut Self,
        left: ConstOrV<Word64, usize>,
        right: ConstOrV<Word32, u32>,
    ) -> V<Word64>;
}
