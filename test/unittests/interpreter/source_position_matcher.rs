// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/source-position-matcher.cc, test/unittests/interpreter/source-position-matcher.h

use crate::lib::memory::allocator;
use crate::lib::set::SetPositionTableEntry;
use crate::lib::tree::eq_tree_const_iterator;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_gt};
use crate::src::codegen::source_position::ne;
use crate::src::codegen::source_position_table::{
    FunctionEntryFilter, IterationFilter, PositionTableEntry, SourcePositionTableIterator,
};
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::objects::bytecode_array::BytecodeArray;
use rt::{Place as _, Ptr, Text as _};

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
        &self,
        original_bytecode: Handle_2<BytecodeArray>,
        optimized_bytecode: Handle_2<BytecodeArray>,
    ) -> bool {
        rt::local!(
            original = SourcePositionTableIterator::construct(
                original_bytecode.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        rt::local!(
            optimized = SourcePositionTableIterator::construct(
                optimized_bytecode.source_position_table(),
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
            self.move_to_next_statement(original, original_expression_entries.p());
            self.move_to_next_statement(optimized, optimized_expression_entries.p());
            if original.done() && optimized.done() {
                return true;
            } else if original.done() {
                return false;
            } else if optimized.done() {
                return false;
            }
            if self.has_new_expression_positions_in_optimized(
                original_expression_entries.p(),
                optimized_expression_entries.p(),
            ) {
                return false;
            }
            self.strip_unneeded_expression_positions(
                original_bytecode,
                original_expression_entries.p(),
                original.code_offset(),
            );
            self.strip_unneeded_expression_positions(
                optimized_bytecode,
                optimized_expression_entries.p(),
                optimized.code_offset(),
            );
            if !self.compare_expression_positions(original_expression_entries.p(), optimized_expression_entries.p()) {
                // Message logged in compare_expression_positions().
                return false;
            }
            // Check original and optimized have matching source positions.
            if ne(original.source_position(), optimized.source_position()) {
                return false;
            }
            if original.code_offset() < last_original_bytecode_offset {
                return false;
            }
            last_original_bytecode_offset = original.code_offset();
            if optimized.code_offset() < last_optimized_bytecode_offset {
                return false;
            }
            last_optimized_bytecode_offset = optimized.code_offset();
            // TODO(oth): Can we compare statement positions are semantically
            // equivalent? e.g. before a bytecode that has debugger observable
            // effects. This is likely non-trivial.
        }
    }

    pub unsafe fn has_new_expression_positions_in_optimized(
        &self,
        original_positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
        optimized_positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
    ) -> bool {
        rt::object!(
            original_set = SetPositionTableEntry::construct_with_position_table_entry(
                original_positions.begin(),
                original_positions.end(),
                rt::zeroed!(PositionTableEntryComparer)
            )
        );
        let mut retval = false;
        for optimized_position in rt::values(optimized_positions.begin().__i, optimized_positions.end().__i) {
            if eq_tree_const_iterator(original_set.find_mut(optimized_position.p()), original_set.end_mut()) {
                retval = true;
            }
        }
        retval
    }

    pub unsafe fn compare_expression_positions(
        &self,
        original_positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
        optimized_positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
    ) -> bool {
        if original_positions.size() != optimized_positions.size() {
            return false;
        }
        if original_positions.size() == 0 {
            return true;
        }
        for i in 0..original_positions.size() {
            let original = *original_positions.at(i);
            let optimized = *original_positions.at(i);
            check_gt!(original.source_position, 0, c"original.source_position > 0");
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
        &self,
        bytecode_array: Handle_2<BytecodeArray>,
        expression_positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
        next_statement_bytecode_offset: i32,
    ) {
        let mut j: usize = 0;
        let mut i: usize = 0;
        while i < expression_positions.size() {
            check!(
                expression_positions.at_mut(i).source_position > 0 && !expression_positions.at_mut(i).is_statement,
                c"expression_positions->at(i).source_position > 0 && !expression_positions->at(i).is_statement"
            );
            let bytecode_end: i32 = if i == expression_positions.size().wrapping_sub(1) {
                next_statement_bytecode_offset
            } else {
                expression_positions.at_mut(i + 1).code_offset
            };
            if self.expression_position_is_needed(
                bytecode_array,
                expression_positions.at_mut(i).code_offset,
                bytecode_end,
            ) {
                expression_positions.at_mut(j).assign(expression_positions.at_mut(i));
                j = j.wrapping_add(1);
            }
            i += 1;
        }
        expression_positions.resize(j);
    }

    pub unsafe fn advance_bytecode_iterator(&self, iterator: Ptr<BytecodeArrayIterator>, bytecode_offset: i32) {
        while iterator.current_offset() != bytecode_offset {
            iterator.advance();
        }
    }

    pub unsafe fn expression_position_is_needed(
        &self,
        bytecode_array: Handle_2<BytecodeArray>,
        start_offset: i32,
        end_offset: i32,
    ) -> bool {
        check_gt!(end_offset, start_offset, c"end_offset > start_offset");
        rt::object!(iterator = BytecodeArrayIterator::construct(bytecode_array, 0));
        self.advance_bytecode_iterator(iterator, start_offset);
        while iterator.current_offset() != end_offset {
            if Bytecodes::is_without_external_side_effects(iterator.current_bytecode()) {
                iterator.advance();
            } else {
                // Bytecode could throw so need an expression position.
                return true;
            }
        }
        false
    }

    pub unsafe fn move_to_next_statement(
        &self,
        iterator: Ptr<SourcePositionTableIterator>,
        positions: Ptr<vector<PositionTableEntry, allocator<PositionTableEntry>>>,
    ) {
        iterator.advance();
        positions.clear();
        while !iterator.done() {
            if iterator.is_statement() {
                break;
            }
            positions.push_back_move(PositionTableEntry::with_offset(
                iterator.code_offset(),
                iterator.source_position().raw(),
                iterator.is_statement(),
                true,
            ));
            iterator.advance();
        }
    }
}
