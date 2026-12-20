// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-position-matcher.cc, test/unittests/interpreter/source-position-matcher.h

use crate::lib::memory::allocator;
use crate::lib::set::SetPositionTableEntry;
use crate::lib::tree::{__tree_node, eq_tree_const_iterator};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_gt, v8_fatal};
use crate::src::builtins::copies::src::base::logging::cmp_gt_impl;
use crate::src::codegen::source_position::ne;
use crate::src::codegen::source_position_table::{
    FunctionEntryFilter, IterationFilter, PositionTableEntry, SourcePositionTableIterator,
};
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bytecode_array::BytecodeArray;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionMatcher {
    pub _empty: u8,
}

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
    pub unsafe fn match_(
        this: *mut Self,
        original_bytecode: Handle<BytecodeArray>,
        optimized_bytecode: Handle<BytecodeArray>,
    ) -> bool {
        rt::local!(
            original = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(original_bytecode.arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::local!(
            optimized = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(optimized_bytecode.arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut last_original_bytecode_offset: i32 = 0;
        let mut last_optimized_bytecode_offset: i32 = 0;
        // Ordered lists of expression positions immediately before the
        // latest statements in each bytecode array.
        rt::scoped!(vector<PositionTableEntry, allocator<PositionTableEntry>>, original_expression_entries = vector::<PositionTableEntry, allocator<PositionTableEntry>>::new());
        rt::scoped!(vector<PositionTableEntry, allocator<PositionTableEntry>>, optimized_expression_entries = vector::<PositionTableEntry, allocator<PositionTableEntry>>::new());
        loop {
            Self::move_to_next_statement(this, original, &raw mut original_expression_entries);
            Self::move_to_next_statement(this, optimized, &raw mut optimized_expression_entries);
            if SourcePositionTableIterator::done(original) && SourcePositionTableIterator::done(optimized) {
                return true;
            } else if SourcePositionTableIterator::done(original) {
                return false;
            } else if SourcePositionTableIterator::done(optimized) {
                return false;
            }
            if Self::has_new_expression_positions_in_optimized(
                this,
                &raw const original_expression_entries,
                &raw const optimized_expression_entries,
            ) {
                return false;
            }
            Self::strip_unneeded_expression_positions(
                this,
                original_bytecode,
                &raw mut original_expression_entries,
                SourcePositionTableIterator::code_offset(original),
            );
            Self::strip_unneeded_expression_positions(
                this,
                optimized_bytecode,
                &raw mut optimized_expression_entries,
                SourcePositionTableIterator::code_offset(optimized),
            );
            if !Self::compare_expression_positions(
                this,
                &raw const original_expression_entries,
                &raw const optimized_expression_entries,
            ) {
                // Message logged in compare_expression_positions().
                return false;
            }
            // Check original and optimized have matching source positions.
            if ne(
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

    pub unsafe fn has_new_expression_positions_in_optimized(
        this: *mut Self,
        original_positions: *const vector<PositionTableEntry, allocator<PositionTableEntry>>,
        optimized_positions: *const vector<PositionTableEntry, allocator<PositionTableEntry>>,
    ) -> bool {
        rt::object!(
            original_set = SetPositionTableEntry::construct_with_f(
                vector::<PositionTableEntry, allocator<PositionTableEntry>>::begin(original_positions),
                vector::<PositionTableEntry, allocator<PositionTableEntry>>::end(original_positions),
                rt::zeroed!(PositionTableEntryComparer)
            )
        );
        let mut retval = false;
        for optimized_position in rt::values(
            vector::<PositionTableEntry, allocator<PositionTableEntry>>::begin(optimized_positions).__i,
            vector::<PositionTableEntry, allocator<PositionTableEntry>>::end(optimized_positions).__i,
        ) {
            if eq_tree_const_iterator::<PositionTableEntry, __tree_node<PositionTableEntry, PositionTableEntry>>(
                SetPositionTableEntry::find_mut_3(original_set, &raw const optimized_position),
                SetPositionTableEntry::end_mut(original_set),
            ) {
                retval = true;
            }
        }
        retval
    }

    pub unsafe fn compare_expression_positions(
        this: *mut Self,
        original_positions: *const vector<PositionTableEntry, allocator<PositionTableEntry>>,
        optimized_positions: *const vector<PositionTableEntry, allocator<PositionTableEntry>>,
    ) -> bool {
        if vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(original_positions)
            != vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(optimized_positions)
        {
            return false;
        }
        if vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(original_positions) == 0 {
            return true;
        }
        for i in 0..vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(original_positions) {
            let original = *vector::<PositionTableEntry, allocator<PositionTableEntry>>::at(original_positions, i);
            let optimized = *vector::<PositionTableEntry, allocator<PositionTableEntry>>::at(original_positions, i);
            let _cmp = cmp_gt_impl(original.source_position, 0);
            rt::check!(_cmp, v8_fatal, c"original.source_position > 0");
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

    pub unsafe fn strip_unneeded_expression_positions(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        expression_positions: *mut vector<PositionTableEntry, allocator<PositionTableEntry>>,
        next_statement_bytecode_offset: i32,
    ) {
        let mut j: usize = 0;
        let mut i: usize = 0;
        while i < vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(expression_positions) {
            check!(
                (*vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, i))
                    .source_position
                    > 0
                    && !(*vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, i))
                        .is_statement,
                c"expression_positions->at(i).source_position > 0 && !expression_positions->at(i).is_statement"
            );
            let bytecode_end: i32 = if i
                == vector::<PositionTableEntry, allocator<PositionTableEntry>>::size(expression_positions)
                    .wrapping_sub(1)
            {
                next_statement_bytecode_offset
            } else {
                (*vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, i + 1))
                    .code_offset
            };
            if Self::expression_position_is_needed(
                this,
                bytecode_array,
                (*vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, i))
                    .code_offset,
                bytecode_end,
            ) {
                PositionTableEntry::assign(
                    vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, j),
                    vector::<PositionTableEntry, allocator<PositionTableEntry>>::at_mut(expression_positions, i),
                );
                j = j.wrapping_add(1);
            }
            i += 1;
        }
        vector::<PositionTableEntry, allocator<PositionTableEntry>>::resize(expression_positions, j);
    }

    pub unsafe fn advance_bytecode_iterator(
        this: *mut Self,
        iterator: *mut BytecodeArrayIterator,
        bytecode_offset: i32,
    ) {
        while BytecodeArrayIterator::current_offset(iterator) != bytecode_offset {
            BytecodeArrayIterator::advance(iterator);
        }
    }

    pub unsafe fn expression_position_is_needed(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        start_offset: i32,
        end_offset: i32,
    ) -> bool {
        check_gt!(end_offset, start_offset, c"end_offset > start_offset");
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
        Self::advance_bytecode_iterator(this, iterator, start_offset);
        while BytecodeArrayIterator::current_offset(iterator) != end_offset {
            if Bytecodes::is_without_external_side_effects(BytecodeArrayIterator::current_bytecode(iterator)) {
                BytecodeArrayIterator::advance(iterator);
            } else {
                // Bytecode could throw so need an expression position.
                return true;
            }
        }
        false
    }

    pub unsafe fn move_to_next_statement(
        this: *mut Self,
        iterator: *mut SourcePositionTableIterator,
        positions: *mut vector<PositionTableEntry, allocator<PositionTableEntry>>,
    ) {
        SourcePositionTableIterator::advance(iterator);
        vector::<PositionTableEntry, allocator<PositionTableEntry>>::clear(positions);
        while !SourcePositionTableIterator::done(iterator) {
            if SourcePositionTableIterator::is_statement(iterator) {
                break;
            }
            vector::<PositionTableEntry, allocator<PositionTableEntry>>::push_back_move(
                positions,
                PositionTableEntry::with_offset(
                    SourcePositionTableIterator::code_offset(iterator),
                    SourcePositionTableIterator::source_position(iterator).raw(),
                    SourcePositionTableIterator::is_statement(iterator),
                    true,
                ),
            );
            SourcePositionTableIterator::advance(iterator);
        }
    }
}
