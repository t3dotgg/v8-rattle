// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/source-range-ast-visitor.cc, src/ast/source-range-ast-visitor.h

use crate::src::ast::ast::{
    AstNode, Block, CaseClause, Expression, FunctionLiteral, ReturnStatement, Statement, SwitchStatement,
    TryCatchStatement, TryFinallyStatement,
};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, AstNodeSourceRanges_vtable, SourceRange, SourceRangeMap, source_range_kind,
};
use crate::src::ast::ast_traversal_visitor::AstTraversalVisitor_SourceRangeAstVisitor;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__hash_table::op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref;
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::zone::zone::ZoneObject;
use crate::src::zone::zone_list::{ZoneList_CaseClause_ptr, ZoneList_Statement_ptr};

impl SourceRangeAstVisitor {
    pub unsafe fn ctor(
        this: *mut Self,
        stack_limit: usize,
        root: *mut Expression,
        source_range_map: *mut SourceRangeMap,
    ) {
        *(this as *mut AstTraversalVisitor_SourceRangeAstVisitor) =
            AstTraversalVisitor_SourceRangeAstVisitor::new(stack_limit, root as *mut AstNode);
        (*this).source_range_map_ = source_range_map;
        (*this).continuation_positions_ = unordered_set_i32::new();
    }

    pub unsafe fn VisitBlock(this: *mut Self, stmt: *mut Block) {
        AstTraversalVisitor_SourceRangeAstVisitor::VisitBlock(
            this as *mut AstTraversalVisitor_SourceRangeAstVisitor,
            stmt,
        );
        let stmts = Block::statements(stmt);
        let enclosingSourceRanges = SourceRangeMap::Find((*this).source_range_map_, stmt as *mut ZoneObject);
        if !enclosingSourceRanges.is_null() {
            rt::check!(
                ((**(enclosingSourceRanges as *const *const AstNodeSourceRanges_vtable)).HasRange)(
                    enclosingSourceRanges,
                    source_range_kind::kContinuation
                ),
                V8_Fatal,
                c"enclosingSourceRanges->HasRange(SourceRangeKind::kContinuation)"
            );
            Self::MaybeRemoveLastContinuationRange(this, stmts);
        }
    }

    pub unsafe fn VisitSwitchStatement(this: *mut Self, stmt: *mut SwitchStatement) {
        AstTraversalVisitor_SourceRangeAstVisitor::VisitSwitchStatement(
            this as *mut AstTraversalVisitor_SourceRangeAstVisitor,
            stmt,
        );
        let clauses = SwitchStatement::cases(stmt);
        let range_1: *mut ZoneList_CaseClause_ptr = clauses;
        for clause in rt::values(ZoneList_CaseClause_ptr::begin(range_1), ZoneList_CaseClause_ptr::end(range_1)) {
            Self::MaybeRemoveLastContinuationRange(this, CaseClause::statements(clause));
        }
    }

    pub unsafe fn VisitFunctionLiteral(this: *mut Self, expr: *mut FunctionLiteral) {
        AstTraversalVisitor_SourceRangeAstVisitor::VisitFunctionLiteral(
            this as *mut AstTraversalVisitor_SourceRangeAstVisitor,
            expr,
        );
        let stmts = FunctionLiteral::body(expr);
        Self::MaybeRemoveLastContinuationRange(this, stmts);
    }

    pub unsafe fn VisitTryCatchStatement(this: *mut Self, stmt: *mut TryCatchStatement) {
        AstTraversalVisitor_SourceRangeAstVisitor::VisitTryCatchStatement(
            this as *mut AstTraversalVisitor_SourceRangeAstVisitor,
            stmt,
        );
        Self::MaybeRemoveContinuationRange(this, &raw mut (*(*stmt).base.try_block()).base.base);
        Self::MaybeRemoveContinuationRangeOfAsyncReturn(this, stmt);
    }

    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        AstTraversalVisitor_SourceRangeAstVisitor::VisitTryFinallyStatement(
            this as *mut AstTraversalVisitor_SourceRangeAstVisitor,
            stmt,
        );
        Self::MaybeRemoveContinuationRange(this, &raw mut (*(*stmt).base.try_block()).base.base);
    }

    pub unsafe fn VisitNode(this: *mut Self, node: *mut AstNode) -> bool {
        let range = SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject);
        if range.is_null() {
            return true;
        }
        if !((**(range as *const *const AstNodeSourceRanges_vtable)).HasRange)(range, source_range_kind::kContinuation)
        {
            return true;
        }
        let mut continuation: SourceRange =
            ((**(range as *const *const AstNodeSourceRanges_vtable)).GetRange)(range, source_range_kind::kContinuation);
        if op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref(
            unordered_set_i32::find(&raw mut (*this).continuation_positions_, &raw const continuation.start),
            unordered_set_i32::end(&raw mut (*this).continuation_positions_),
        ) {
            ((**(range as *const *const AstNodeSourceRanges_vtable)).RemoveContinuationRange)(range);
        } else {
            unordered_set_i32::emplace_i32_ref(&raw mut (*this).continuation_positions_, &raw mut continuation.start);
        }
        true
    }

    pub unsafe fn MaybeRemoveContinuationRange(this: *mut Self, last_statement: *mut Statement) {
        let mut last_range: *mut AstNodeSourceRanges = std::ptr::null_mut::<AstNodeSourceRanges>();
        if (*last_statement).base.IsExpressionStatement()
            && (*(*AstNode::AsExpressionStatement(last_statement as *mut AstNode)).expression()).base.IsThrow()
        {
            // For ThrowStatement, source range is tied to Throw expression not
            // ExpressionStatement.
            last_range = SourceRangeMap::Find(
                (*this).source_range_map_,
                (*AstNode::AsExpressionStatement(last_statement as *mut AstNode)).expression() as *mut ZoneObject,
            );
        } else {
            last_range = SourceRangeMap::Find((*this).source_range_map_, last_statement as *mut ZoneObject);
        }
        if last_range.is_null() {
            return;
        }
        if ((**(last_range as *const *const AstNodeSourceRanges_vtable)).HasRange)(
            last_range,
            source_range_kind::kContinuation,
        ) {
            ((**(last_range as *const *const AstNodeSourceRanges_vtable)).RemoveContinuationRange)(last_range);
        }
    }

    pub unsafe fn MaybeRemoveLastContinuationRange(this: *mut Self, statements: *mut ZoneList_Statement_ptr) {
        if ZoneList_Statement_ptr::is_empty(statements) {
            return;
        }
        Self::MaybeRemoveContinuationRange(this, *ZoneList_Statement_ptr::last(statements));
    }
}

pub unsafe fn FindLastNonSyntheticStatement(statements: *mut ZoneList_Statement_ptr) -> *mut Statement {
    let mut i: i32 = ZoneList_Statement_ptr::length(statements).wrapping_sub(1);
    while i >= 0 {
        'next: {
            let stmt = *ZoneList_Statement_ptr::at(statements, i);
            if (*stmt).base.IsReturnStatement()
                && ReturnStatement::is_synthetic_async_return(AstNode::AsReturnStatement(stmt as *mut AstNode))
            {
                break 'next;
            }
            return stmt;
        }
        i = i.wrapping_sub(1);
    }
    std::ptr::null_mut::<Statement>()
}

impl SourceRangeAstVisitor {
    pub unsafe fn MaybeRemoveContinuationRangeOfAsyncReturn(this: *mut Self, try_catch_stmt: *mut TryCatchStatement) {
        // Detect try-catch inserted by NewTryCatchStatementForAsyncAwait in the
        // parser (issued for async functions, including async generators), and
        // remove the continuation range of the last statement, such that the
        // range of the enclosing function body is used.
        if TryCatchStatement::is_try_catch_for_async(try_catch_stmt) {
            let last_non_synthetic =
                FindLastNonSyntheticStatement(Block::statements((*try_catch_stmt).base.try_block()));
            if !last_non_synthetic.is_null() {
                Self::MaybeRemoveContinuationRange(this, last_non_synthetic);
            }
        }
    }
}

// Post-processes generated source ranges while the AST structure still exists.
//
// In particular, SourceRangeAstVisitor
//
// 1. deduplicates continuation source ranges, only keeping the outermost one.
// See also: https://crbug.com/v8/8539.
//
// 2. removes the source range associated with the final statement in a block
// or function body if the parent itself has a source range associated with it.
// See also: https://crbug.com/v8/8381.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeAstVisitor {
    pub base: AstTraversalVisitor_SourceRangeAstVisitor,
    pub source_range_map_: *mut SourceRangeMap,
    pub continuation_positions_: unordered_set_i32,
}

impl rt::Destroy for SourceRangeAstVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeAstVisitor) { SourceRangeAstVisitor::dtor(this) }
}

impl SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_i32::dtor(&raw mut (*this).continuation_positions_);
        AstTraversalVisitor_SourceRangeAstVisitor::dtor(this as *mut AstTraversalVisitor_SourceRangeAstVisitor);
    }
}
