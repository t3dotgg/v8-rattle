// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-position-matcher.cc, test/unittests/interpreter/source-position-matcher.h

use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1};
use crate::lib::__vector::vector::vector_PositionTableEntry;
use crate::lib::set::set_3e78;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::builtins::copies::src::base::logging::CmpGTImpl_isize_i32;
use crate::src::codegen::source_position::op_ne;
use crate::src::codegen::source_position_table::{PositionTableEntry, SourcePositionTableIterator};
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bytecode_array::BytecodeArray;

/// Comparer for PositionTableEntry instances.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PositionTableEntryComparer {
    pub _empty: u8,
}

impl PositionTableEntryComparer {
    #[inline]
    pub unsafe fn call(self, lhs: PositionTableEntry, rhs: PositionTableEntry) -> bool {
        let lhs_type_score = self.type_score(lhs);
        let rhs_type_score = self.type_score(rhs);
        if lhs_type_score == rhs_type_score {
            lhs.source_position < rhs.source_position
        } else {
            lhs_type_score < rhs_type_score
        }
    }

    #[inline]
    pub unsafe fn type_score(self, entry: PositionTableEntry) -> i32 { if entry.is_statement { 1 } else { 0 } }
}

impl SourcePositionMatcher {
    ///
    /// The principles for comparing source positions in bytecode arrays
    /// are:
    ///
    /// 1. The number of statement positions must be the same in both.
    ///
    /// 2. Statement positions may be moved provide they do not affect the
    ///    debuggers causal view of the v8 heap and local state. This means
    ///    statement positions may be moved when their initial position is
    ///    on bytecodes that manipulate the accumulator and temporary
    ///    registers.
    ///
    /// 3. When duplicate expression positions are present, either may
    ///    be dropped.
    ///
    /// 4. Expression positions may be applied to later bytecodes in the
    ///    bytecode array if the current bytecode does not throw.
    ///
    /// 5. Expression positions may be dropped when they are applied to
    ///    bytecodes that manipulate local frame state and immediately
    ///    proceeded by another source position.
    ///
    /// 6. The relative ordering of source positions must be preserved.
    ///
    pub unsafe fn Match(
        this: *mut Self,
        original_bytecode: Handle<BytecodeArray>,
        optimized_bytecode: Handle<BytecodeArray>,
    ) -> bool {
        rt::local!(original, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            original,
            BytecodeArray::SourcePositionTable(original_bytecode.internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        rt::local!(optimized, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            optimized,
            BytecodeArray::SourcePositionTable(optimized_bytecode.internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut last_original_bytecode_offset: i32 = 0;
        let mut last_optimized_bytecode_offset: i32 = 0;
        // Ordered lists of expression positions immediately before the
        // latest statements in each bytecode array.
        let mut original_expression_entries = vector_PositionTableEntry::new();
        let _original_expression_entries = rt::guard(&raw mut original_expression_entries);
        let mut optimized_expression_entries = vector_PositionTableEntry::new();
        let _optimized_expression_entries = rt::guard(&raw mut optimized_expression_entries);
        loop {
            Self::MoveToNextStatement(this, original, &raw mut original_expression_entries);
            Self::MoveToNextStatement(this, optimized, &raw mut optimized_expression_entries);
            if SourcePositionTableIterator::done(original) && SourcePositionTableIterator::done(optimized) {
                return true;
            } else if SourcePositionTableIterator::done(original) {
                return false;
            } else if SourcePositionTableIterator::done(optimized) {
                return false;
            }
            if Self::HasNewExpressionPositionsInOptimized(
                this,
                &raw const original_expression_entries,
                &raw const optimized_expression_entries,
            ) {
                return false;
            }
            Self::StripUnneededExpressionPositions(
                this,
                original_bytecode,
                &raw mut original_expression_entries,
                SourcePositionTableIterator::code_offset(original),
            );
            Self::StripUnneededExpressionPositions(
                this,
                optimized_bytecode,
                &raw mut optimized_expression_entries,
                SourcePositionTableIterator::code_offset(optimized),
            );
            if !Self::CompareExpressionPositions(
                this,
                &raw const original_expression_entries,
                &raw const optimized_expression_entries,
            ) {
                // Message logged in CompareExpressionPositions().
                return false;
            }
            // Check original and optimized have matching source positions.
            if op_ne(
                SourcePositionTableIterator::source_position(original),
                SourcePositionTableIterator::source_position(optimized),
            ) {
                return false;
            }
            if SourcePositionTableIterator::code_offset(original) < last_original_bytecode_offset {
                return false;
            }
            last_original_bytecode_offset = SourcePositionTableIterator::code_offset(original);
            if SourcePositionTableIterator::code_offset(optimized) < last_optimized_bytecode_offset {
                return false;
            }
            last_optimized_bytecode_offset = SourcePositionTableIterator::code_offset(optimized);
            // TODO(oth): Can we compare statement positions are semantically
            // equivalent? e.g. before a bytecode that has debugger observable
            // effects. This is likely non-trivial.
        }
    }

    pub unsafe fn HasNewExpressionPositionsInOptimized(
        this: *mut Self,
        original_positions: *const vector_PositionTableEntry,
        optimized_positions: *const vector_PositionTableEntry,
    ) -> bool {
        rt::local!(original_set, set_3e78);
        set_3e78::ctor_1299(
            original_set,
            vector_PositionTableEntry::begin_const(original_positions),
            vector_PositionTableEntry::end_const(original_positions),
            rt::zeroed!(PositionTableEntryComparer),
        );
        let _original_set = rt::guard(original_set);
        let mut retval = false;
        for optimized_position in rt::values(
            vector_PositionTableEntry::begin_const(optimized_positions).__i_,
            vector_PositionTableEntry::end_const(optimized_positions).__i_,
        ) {
            if __Cr_op_eq_T_T_750d1::<PositionTableEntry, __Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>(
                set_3e78::find_PositionTableEntry_ref(original_set, &raw const optimized_position),
                set_3e78::__Cr_end_f4c17::<__Cr___tree_node_c55ed<PositionTableEntry, PositionTableEntry>>(
                    original_set,
                ),
            ) {
                retval = true;
            }
        }
        retval
    }

    pub unsafe fn CompareExpressionPositions(
        this: *mut Self,
        original_positions: *const vector_PositionTableEntry,
        optimized_positions: *const vector_PositionTableEntry,
    ) -> bool {
        if vector_PositionTableEntry::size(original_positions) != vector_PositionTableEntry::size(optimized_positions) {
            return false;
        }
        if vector_PositionTableEntry::size(original_positions) == 0 {
            return true;
        }
        for i in 0..vector_PositionTableEntry::size(original_positions) {
            let original = *vector_PositionTableEntry::__Cr_at_usize_const_2bde3(original_positions, i);
            let optimized = *vector_PositionTableEntry::__Cr_at_usize_const_2bde3(original_positions, i);
            let _cmp = CmpGTImpl_isize_i32(original.source_position, 0);
            rt::check!(_cmp, V8_Fatal, c"original.source_position > 0");
            if original.is_statement
                || optimized.is_statement
                || original.source_position != optimized.source_position
                || original.source_position < 0
            {
                return false;
            }
        }
        true
    }

    pub unsafe fn StripUnneededExpressionPositions(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        expression_positions: *mut vector_PositionTableEntry,
        next_statement_bytecode_offset: i32,
    ) {
        let mut j: usize = 0;
        let mut i: usize = 0;
        while i < vector_PositionTableEntry::size(expression_positions) {
            rt::check!(
                (*vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, i)).source_position > 0
                    && !(*vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, i)).is_statement,
                V8_Fatal,
                c"expression_positions->at(i).source_position > 0 && !expression_positions->at(i).is_statement"
            );
            let bytecode_end: i32 = if i == vector_PositionTableEntry::size(expression_positions).wrapping_sub(1) {
                next_statement_bytecode_offset
            } else {
                (*vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, i.wrapping_add(1))).code_offset
            };
            if Self::ExpressionPositionIsNeeded(
                this,
                bytecode_array,
                (*vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, i)).code_offset,
                bytecode_end,
            ) {
                PositionTableEntry::op_assign(
                    vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, j),
                    vector_PositionTableEntry::__Cr_at_usize_ca7ed(expression_positions, i),
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        vector_PositionTableEntry::__Cr_resize_usize_76346(expression_positions, j);
    }

    pub unsafe fn AdvanceBytecodeIterator(this: *mut Self, iterator: *mut BytecodeArrayIterator, bytecode_offset: i32) {
        while BytecodeArrayIterator::current_offset(iterator) != bytecode_offset {
            BytecodeArrayIterator::Advance(iterator);
        }
    }

    pub unsafe fn ExpressionPositionIsNeeded(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        start_offset: i32,
        end_offset: i32,
    ) -> bool {
        let _cmp = CmpGTImpl_i32_i32(end_offset, start_offset);
        rt::check!(_cmp, V8_Fatal, c"end_offset > start_offset");
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(iterator, bytecode_array, 0);
        let _iterator = rt::guard(iterator);
        Self::AdvanceBytecodeIterator(this, iterator, start_offset);
        while BytecodeArrayIterator::current_offset(iterator) != end_offset {
            if Bytecodes::IsWithoutExternalSideEffects(BytecodeArrayIterator::current_bytecode(iterator)) {
                BytecodeArrayIterator::Advance(iterator);
            } else {
                // Bytecode could throw so need an expression position.
                return true;
            }
        }
        false
    }

    pub unsafe fn MoveToNextStatement(
        this: *mut Self,
        iterator: *mut SourcePositionTableIterator,
        positions: *mut vector_PositionTableEntry,
    ) {
        SourcePositionTableIterator::Advance(iterator);
        vector_PositionTableEntry::__Cr_clear_b473f(positions);
        while !SourcePositionTableIterator::done(iterator) {
            if SourcePositionTableIterator::is_statement(iterator) {
                break;
            }
            vector_PositionTableEntry::__Cr_push_back_T_780bf(
                positions,
                PositionTableEntry::new_i32(
                    SourcePositionTableIterator::code_offset(iterator),
                    SourcePositionTableIterator::source_position(iterator).raw(),
                    SourcePositionTableIterator::is_statement(iterator),
                    true,
                ),
            );
            SourcePositionTableIterator::Advance(iterator);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionMatcher {
    pub _empty: u8,
}
