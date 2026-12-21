// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/source-range-ast-visitor.cc, src/ast/source-range-ast-visitor.h

use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::ast::ast::{
    AstNode, Block, Expression, FunctionLiteral, Statement, SwitchStatement, TryCatchStatement, TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::{AstNodeSourceRanges, SourceRangeKind, SourceRangeMap};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor;
use crate::src::base::logging::check;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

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
    pub source_range_map: Ptr<SourceRangeMap>,
    pub continuation_positions: UnorderedSetI32EqualTo,
}

rt::derives!(SourceRangeAstVisitor, base: AstTraversalVisitor<SourceRangeAstVisitor>);

impl SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.continuation_positions.destroy();
        AstTraversalVisitor::<Self>::destroy(self);
    }
}

impl rt::Destroy for SourceRangeAstVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeAstVisitor) { SourceRangeAstVisitor::destroy(&*this) }
}

impl SourceRangeAstVisitor {
    pub unsafe fn construct(&self, stack_limit: usize, root: Ptr<Expression>, source_range_map: Ptr<SourceRangeMap>) {
        *self.p().cast::<AstTraversalVisitor<Self>>().m() = AstTraversalVisitor::new(stack_limit, root.cast());
        self.m().source_range_map = source_range_map;
        self.m().continuation_positions = UnorderedSetI32EqualTo::new();
    }

    pub unsafe fn visit_block(&self, stmt: Ptr<Block>) {
        AstTraversalVisitor::<Self>::visit_block(self, stmt);
        let stmts = stmt.statements();
        let enclosing_source_ranges = self.source_range_map.find(stmt.cast());
        if !enclosing_source_ranges.is_null() {
            check!(
                enclosing_source_ranges.has_range(SourceRangeKind::Continuation),
                c"enclosingSourceRanges->HasRange(SourceRangeKind::kContinuation)"
            );
            self.maybe_remove_last_continuation_range(stmts);
        }
    }

    pub unsafe fn visit_switch_statement(&self, stmt: Ptr<SwitchStatement>) {
        AstTraversalVisitor::<Self>::visit_switch_statement(self, stmt);
        let clauses = stmt.cases();
        for clause in rt::values(clauses.begin_mut(), clauses.end_mut()) {
            self.maybe_remove_last_continuation_range(clause.statements());
        }
    }

    pub unsafe fn visit_function_literal(&self, expr: Ptr<FunctionLiteral>) {
        AstTraversalVisitor::<Self>::visit_function_literal(self, expr);
        let stmts = expr.body();
        self.maybe_remove_last_continuation_range(stmts);
    }

    pub unsafe fn visit_try_catch_statement(&self, stmt: Ptr<TryCatchStatement>) {
        AstTraversalVisitor::<Self>::visit_try_catch_statement(self, stmt);
        self.maybe_remove_continuation_range(stmt.try_block().base.base.p());
        self.maybe_remove_continuation_range_of_async_return(stmt);
    }

    pub unsafe fn visit_try_finally_statement(&self, stmt: Ptr<TryFinallyStatement>) {
        AstTraversalVisitor::<Self>::visit_try_finally_statement(self, stmt);
        self.maybe_remove_continuation_range(stmt.try_block().base.base.p());
    }

    pub unsafe fn visit_node(&self, node: Ptr<AstNode>) -> bool {
        let range = self.source_range_map.find(node.cast());
        if range.is_null() {
            return true;
        }
        if !range.has_range(SourceRangeKind::Continuation) {
            return true;
        }
        // Called in pre-order. In case of conflicting continuation ranges, only the
        // outermost range may survive.

        let mut continuation = range.get_range(SourceRangeKind::Continuation);
        if ne_hash_const_iterator(
            self.continuation_positions.find_mut(continuation.start.p()),
            self.continuation_positions.end_mut(),
        ) {
            range.dyn_remove_continuation_range();
        } else {
            self.continuation_positions.emplace::<Ptr<i32>>(continuation.start.p());
        }
        true
    }

    pub unsafe fn maybe_remove_continuation_range(&self, last_statement: Ptr<Statement>) {
        let last_range: Ptr<AstNodeSourceRanges> = if last_statement.is_expression_statement()
            && last_statement.as_expression_statement().expression().is_throw()
        {
            // For ThrowStatement, source range is tied to Throw expression not
            // ExpressionStatement.
            self.source_range_map.find(last_statement.as_expression_statement().expression().cast())
        } else {
            self.source_range_map.find(last_statement.cast())
        };
        if last_range.is_null() {
            return;
        }
        if last_range.has_range(SourceRangeKind::Continuation) {
            last_range.dyn_remove_continuation_range();
        }
    }

    pub unsafe fn maybe_remove_last_continuation_range(&self, statements: Ptr<ZoneList<Ptr<Statement>>>) {
        if statements.is_empty() {
            return;
        }
        self.maybe_remove_continuation_range(*statements.last());
    }
}

pub unsafe fn find_last_non_synthetic_statement(statements: Ptr<ZoneList<Ptr<Statement>>>) -> Ptr<Statement> {
    let mut i = statements.length().wrapping_sub(1);
    while i >= 0 {
        'next: {
            let stmt = *statements.at(i);
            if stmt.is_return_statement() && stmt.as_return_statement().is_synthetic_async_return() {
                break 'next;
            }
            return stmt;
        }
        i -= 1;
    }
    Ptr::null()
}

impl SourceRangeAstVisitor {
    pub unsafe fn maybe_remove_continuation_range_of_async_return(&self, try_catch_stmt: Ptr<TryCatchStatement>) {
        // Detect try-catch inserted by NewTryCatchStatementForAsyncAwait in the
        // parser (issued for async functions, including async generators), and
        // remove the continuation range of the last statement, such that the
        // range of the enclosing function body is used.
        if try_catch_stmt.is_try_catch_for_async() {
            let last_non_synthetic = find_last_non_synthetic_statement(try_catch_stmt.try_block().statements());
            if !last_non_synthetic.is_null() {
                self.maybe_remove_continuation_range(last_non_synthetic);
            }
        }
    }
}
