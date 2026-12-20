// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/source-range-ast-visitor.cc, src/ast/source-range-ast-visitor.h

use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::ast::ast::{
    AstNode, Block, CaseClause, Expression, FunctionLiteral, ReturnStatement, Statement, SwitchStatement,
    TryCatchStatement, TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, AstNodeSourceRangesVtable, SourceRange, SourceRangeKind, SourceRangeMap,
};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::base::logging::check;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_list::ZoneList;

/// Post-processes generated source ranges while the AST structure still exists.
///
/// In particular, SourceRangeAstVisitor
///
/// 1. deduplicates continuation source ranges, only keeping the outermost one.
/// See also: https://crbug.com/v8/8539.
///
/// 2. removes the source range associated with the final statement in a block
/// or function body if the parent itself has a source range associated with it.
/// See also: https://crbug.com/v8/8381.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeAstVisitor {
    pub base: AstTraversalVisitor<SourceRangeAstVisitor>,
    pub source_range_map: *mut SourceRangeMap,
    pub continuation_positions: UnorderedSetI32EqualTo,
}

impl SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetI32EqualTo::destroy(&raw mut (*this).continuation_positions);
        AstTraversalVisitor::<Self>::destroy(this as *mut AstTraversalVisitor<Self>);
    }
}

impl rt::Destroy for SourceRangeAstVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeAstVisitor) { SourceRangeAstVisitor::destroy(this) }
}

impl SourceRangeAstVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        stack_limit: usize,
        root: *mut Expression,
        source_range_map: *mut SourceRangeMap,
    ) {
        *(this as *mut AstTraversalVisitor<Self>) = AstTraversalVisitor::<Self>::new(stack_limit, root as *mut AstNode);
        (*this).source_range_map = source_range_map;
        (*this).continuation_positions = UnorderedSetI32EqualTo::new();
    }

    pub unsafe fn visit_block(this: *mut Self, stmt: *mut Block) {
        AstTraversalVisitor::<Self>::visit_block(this as *mut AstTraversalVisitor<Self>, stmt);
        let stmts = Block::statements(stmt);
        let enclosing_source_ranges = SourceRangeMap::find((*this).source_range_map, stmt as *mut ZoneObject);
        if !enclosing_source_ranges.is_null() {
            check!(
                ((**(enclosing_source_ranges as *const *const AstNodeSourceRangesVtable)).has_range)(
                    enclosing_source_ranges,
                    SourceRangeKind::Continuation as i32
                ),
                c"enclosingSourceRanges->HasRange(SourceRangeKind::kContinuation)"
            );
            Self::maybe_remove_last_continuation_range(this, stmts);
        }
    }

    pub unsafe fn visit_switch_statement(this: *mut Self, stmt: *mut SwitchStatement) {
        AstTraversalVisitor::<Self>::visit_switch_statement(this as *mut AstTraversalVisitor<Self>, stmt);
        let clauses = SwitchStatement::cases(stmt);
        for clause in rt::values(ZoneList::<*mut CaseClause>::begin(clauses), ZoneList::<*mut CaseClause>::end(clauses))
        {
            Self::maybe_remove_last_continuation_range(this, CaseClause::statements(clause));
        }
    }

    pub unsafe fn visit_function_literal(this: *mut Self, expr: *mut FunctionLiteral) {
        AstTraversalVisitor::<Self>::visit_function_literal(this as *mut AstTraversalVisitor<Self>, expr);
        let stmts = FunctionLiteral::body(expr);
        Self::maybe_remove_last_continuation_range(this, stmts);
    }

    pub unsafe fn visit_try_catch_statement(this: *mut Self, stmt: *mut TryCatchStatement) {
        AstTraversalVisitor::<Self>::visit_try_catch_statement(this as *mut AstTraversalVisitor<Self>, stmt);
        Self::maybe_remove_continuation_range(this, &raw mut (*(*stmt).base.try_block()).base.base);
        Self::maybe_remove_continuation_range_of_async_return(this, stmt);
    }

    pub unsafe fn visit_try_finally_statement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        AstTraversalVisitor::<Self>::visit_try_finally_statement(this as *mut AstTraversalVisitor<Self>, stmt);
        Self::maybe_remove_continuation_range(this, &raw mut (*(*stmt).base.try_block()).base.base);
    }

    pub unsafe fn visit_node(this: *mut Self, node: *mut AstNode) -> bool {
        let range = SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject);
        if range.is_null() {
            return true;
        }
        if !((**(range as *const *const AstNodeSourceRangesVtable)).has_range)(
            range,
            SourceRangeKind::Continuation as i32,
        ) {
            return true;
        }
        // Called in pre-order. In case of conflicting continuation ranges, only the
        // outermost range may survive.

        let mut continuation: SourceRange = ((**(range as *const *const AstNodeSourceRangesVtable)).get_range)(
            range,
            SourceRangeKind::Continuation as i32,
        );
        if ne_hash_const_iterator::<i32, i32>(
            UnorderedSetI32EqualTo::find(&raw mut (*this).continuation_positions, &raw const continuation.start),
            UnorderedSetI32EqualTo::end(&raw mut (*this).continuation_positions),
        ) {
            ((**(range as *const *const AstNodeSourceRangesVtable)).remove_continuation_range)(range);
        } else {
            UnorderedSetI32EqualTo::emplace::<*mut i32>(
                &raw mut (*this).continuation_positions,
                &raw mut continuation.start,
            );
        }
        true
    }

    pub unsafe fn maybe_remove_continuation_range(this: *mut Self, last_statement: *mut Statement) {
        let last_range: *mut AstNodeSourceRanges = if (*last_statement).base.is_expression_statement()
            && (*(*AstNode::as_expression_statement(last_statement as *mut AstNode)).expression()).base.is_throw()
        {
            // For ThrowStatement, source range is tied to Throw expression not
            // ExpressionStatement.
            SourceRangeMap::find(
                (*this).source_range_map,
                (*AstNode::as_expression_statement(last_statement as *mut AstNode)).expression() as *mut ZoneObject,
            )
        } else {
            SourceRangeMap::find((*this).source_range_map, last_statement as *mut ZoneObject)
        };
        if last_range.is_null() {
            return;
        }
        if ((**(last_range as *const *const AstNodeSourceRangesVtable)).has_range)(
            last_range,
            SourceRangeKind::Continuation as i32,
        ) {
            ((**(last_range as *const *const AstNodeSourceRangesVtable)).remove_continuation_range)(last_range);
        }
    }

    pub unsafe fn maybe_remove_last_continuation_range(this: *mut Self, statements: *mut ZoneList<*mut Statement>) {
        if ZoneList::<*mut Statement>::is_empty(statements) {
            return;
        }
        Self::maybe_remove_continuation_range(this, *ZoneList::<*mut Statement>::last(statements));
    }
}

pub unsafe fn find_last_non_synthetic_statement(statements: *mut ZoneList<*mut Statement>) -> *mut Statement {
    let mut i = ZoneList::<*mut Statement>::length(statements).wrapping_sub(1);
    while i >= 0 {
        'next: {
            let stmt = *ZoneList::<*mut Statement>::at(statements, i);
            if (*stmt).base.is_return_statement()
                && ReturnStatement::is_synthetic_async_return(AstNode::as_return_statement(stmt as *mut AstNode))
            {
                break 'next;
            }
            return stmt;
        }
        i -= 1;
    }
    std::ptr::null_mut::<Statement>()
}

impl SourceRangeAstVisitor {
    pub unsafe fn maybe_remove_continuation_range_of_async_return(
        this: *mut Self,
        try_catch_stmt: *mut TryCatchStatement,
    ) {
        // Detect try-catch inserted by NewTryCatchStatementForAsyncAwait in the
        // parser (issued for async functions, including async generators), and
        // remove the continuation range of the last statement, such that the
        // range of the enclosing function body is used.
        if TryCatchStatement::is_try_catch_for_async(try_catch_stmt) {
            let last_non_synthetic =
                find_last_non_synthetic_statement(Block::statements((*try_catch_stmt).base.try_block()));
            if !last_non_synthetic.is_null() {
                Self::maybe_remove_continuation_range(this, last_non_synthetic);
            }
        }
    }
}
