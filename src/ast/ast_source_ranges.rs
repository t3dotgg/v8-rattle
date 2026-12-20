// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-source-ranges.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::map::{MapAstNodeSourceRanges, __map_iterator, eq};
use crate::lib::tree::{TreeIteratorAstNodeSourceRanges, TreeNodeAstNodeSourceRanges};
use crate::src::ast::ast::{
    BinaryOperation, Block, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement,
};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneMap, ZoneVector};

/// Specifies a range within the source code. {start} is 0-based and inclusive,
/// {end} is 0-based and exclusive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRange {
    pub start: i32,
    pub end: i32,
}
const _: () = assert!(SourceRange::FUNCTION_LITERAL_SOURCE_POSITION == NO_SOURCE_POSITION - 1);

impl SourceRange {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_start(NO_SOURCE_POSITION, NO_SOURCE_POSITION) }

    #[inline]
    pub unsafe fn with_start(start: i32, end: i32) -> Self { Self { start, end } }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.start == NO_SOURCE_POSITION }

    #[inline]
    pub unsafe fn empty() -> Self { Self::new() }

    #[inline]
    pub unsafe fn open_ended(start: i32) -> Self { Self::with_start(start, NO_SOURCE_POSITION) }

    #[inline]
    pub unsafe fn continuation_of(that: Self, end: i32) -> Self {
        if that.is_empty() { Self::empty() } else { Self::with_start(that.end, end) }
    }

    pub const FUNCTION_LITERAL_SOURCE_POSITION: i32 = -2;

    /// Source ranges associated with a function literal do not contain real
    /// source positions; instead, they are created with special marker values.
    /// These are later recognized and rewritten during processing in
    /// Coverage::collect().
    #[inline]
    pub unsafe fn function_literal_marker_range() -> Self {
        Self::with_start(Self::FUNCTION_LITERAL_SOURCE_POSITION, Self::FUNCTION_LITERAL_SOURCE_POSITION)
    }
}

impl New for SourceRange {
    #[inline(always)]
    unsafe fn new() -> Self { SourceRange::new() }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SourceRangeKind {
    Body,
    Catch,
    Continuation,
    Else,
    Finally,
    Right,
    Then,
}

impl SourceRangeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn source_range_kind(number: i32) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeSourceRanges {
    pub vptr: *const rt::Table,
}

impl AstNodeSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const AST_NODE_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeSourceRangesVtable {
    pub destroy: unsafe fn(*mut AstNodeSourceRanges),
    pub delete: unsafe fn(*mut AstNodeSourceRanges),
    pub get_range: unsafe fn(*mut AstNodeSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut AstNodeSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut AstNodeSourceRanges),
}

pub static AST_NODE_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<AstNodeSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AstNodeSourceRangesVtable {
            destroy: AstNodeSourceRanges::destroy,
            delete: |p0| unsafe {
                AstNodeSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<AstNodeSourceRanges>());
            },
            get_range: |p0, p1| rt::pure_virtual(),
            has_range: |p0, p1| rt::pure_virtual(),
            remove_continuation_range: AstNodeSourceRanges::remove_continuation_range,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range: SourceRange,
}

impl BinaryOperationSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range };
        this.base.vptr = &raw const BINARY_OPERATION_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).right_range }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Right) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationSourceRangesVtable {
    pub destroy: unsafe fn(*mut BinaryOperationSourceRanges),
    pub delete: unsafe fn(*mut BinaryOperationSourceRanges),
    pub get_range: unsafe fn(*mut BinaryOperationSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut BinaryOperationSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut BinaryOperationSourceRanges),
}

pub static BINARY_OPERATION_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<BinaryOperationSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BinaryOperationSourceRangesVtable {
            destroy: BinaryOperationSourceRanges::destroy,
            delete: |p0| unsafe {
                BinaryOperationSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BinaryOperationSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                BinaryOperationSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                BinaryOperationSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub continuation_position: i32,
}

impl ContinuationSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), continuation_position };
        this.base.vptr = &raw const CONTINUATION_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::open_ended((*this).continuation_position)
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { (*this).continuation_position = NO_SOURCE_POSITION; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationSourceRangesVtable {
    pub destroy: unsafe fn(*mut ContinuationSourceRanges),
    pub delete: unsafe fn(*mut ContinuationSourceRanges),
    pub get_range: unsafe fn(*mut ContinuationSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut ContinuationSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut ContinuationSourceRanges),
}

pub static CONTINUATION_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<ContinuationSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContinuationSourceRangesVtable {
            destroy: ContinuationSourceRanges::destroy,
            delete: |p0| unsafe {
                ContinuationSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ContinuationSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: ContinuationSourceRanges::remove_continuation_range,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockSourceRanges {
    pub base: ContinuationSourceRanges,
}

impl BlockSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ContinuationSourceRanges::destroy(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const BLOCK_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockSourceRangesVtable {
    pub destroy: unsafe fn(*mut BlockSourceRanges),
    pub delete: unsafe fn(*mut BlockSourceRanges),
    pub get_range: unsafe fn(*mut BlockSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut BlockSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut BlockSourceRanges),
}

pub static BLOCK_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<BlockSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BlockSourceRangesVtable {
            destroy: BlockSourceRanges::destroy,
            delete: |p0| unsafe {
                BlockSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BlockSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            remove_continuation_range: |p0| unsafe {
                ContinuationSourceRanges::remove_continuation_range(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClauseSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range: SourceRange,
}

impl CaseClauseSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range };
        this.base.vptr = &raw const CASE_CLAUSE_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).body_range }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Body) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClauseSourceRangesVtable {
    pub destroy: unsafe fn(*mut CaseClauseSourceRanges),
    pub delete: unsafe fn(*mut CaseClauseSourceRanges),
    pub get_range: unsafe fn(*mut CaseClauseSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut CaseClauseSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut CaseClauseSourceRanges),
}

pub static CASE_CLAUSE_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<CaseClauseSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CaseClauseSourceRangesVtable {
            destroy: CaseClauseSourceRanges::destroy,
            delete: |p0| unsafe {
                CaseClauseSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CaseClauseSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                CaseClauseSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                CaseClauseSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_ranges: ZoneVector<SourceRange>,
    pub else_ranges: ZoneVector<SourceRange>,
}

impl ConditionalChainSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self {
            base: AstNodeSourceRanges::new(),
            then_ranges: ZoneVector::<SourceRange>::new(zone),
            else_ranges: ZoneVector::<SourceRange>::new(zone),
        };
        this.base.vptr = &raw const CONDITIONAL_CHAIN_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range_at_index(this: *mut Self, kind: SourceRangeKind, index: usize) -> SourceRange {
        if matches!(kind, SourceRangeKind::Then) {
            return *ZoneVector::<SourceRange>::index(&raw mut (*this).then_ranges, index);
        }
        *ZoneVector::<SourceRange>::index(&raw mut (*this).else_ranges, index)
    }

    #[inline]
    pub unsafe fn add_then_ranges(this: *mut Self, range: *const SourceRange) {
        ZoneVector::<SourceRange>::push_back(&raw mut (*this).then_ranges, range);
    }

    #[inline]
    pub unsafe fn add_else_range(this: *mut Self, else_range: *const SourceRange) {
        ZoneVector::<SourceRange>::push_back(&raw mut (*this).else_ranges, else_range);
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange { unreachable!() }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainSourceRangesVtable {
    pub destroy: unsafe fn(*mut ConditionalChainSourceRanges),
    pub delete: unsafe fn(*mut ConditionalChainSourceRanges),
    pub get_range: unsafe fn(*mut ConditionalChainSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut ConditionalChainSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut ConditionalChainSourceRanges),
}

pub static CONDITIONAL_CHAIN_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<ConditionalChainSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalChainSourceRangesVtable {
            destroy: ConditionalChainSourceRanges::destroy,
            delete: |p0| unsafe {
                ConditionalChainSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ConditionalChainSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ConditionalChainSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                ConditionalChainSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_range: SourceRange,
    pub else_range: SourceRange,
}

impl ConditionalSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), then_range, else_range };
        this.base.vptr = &raw const CONDITIONAL_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            SourceRangeKind::Then => (*this).then_range,
            SourceRangeKind::Else => (*this).else_range,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Then | SourceRangeKind::Else)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSourceRangesVtable {
    pub destroy: unsafe fn(*mut ConditionalSourceRanges),
    pub delete: unsafe fn(*mut ConditionalSourceRanges),
    pub get_range: unsafe fn(*mut ConditionalSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut ConditionalSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut ConditionalSourceRanges),
}

pub static CONDITIONAL_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<ConditionalSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSourceRangesVtable {
            destroy: ConditionalSourceRanges::destroy,
            delete: |p0| unsafe {
                ConditionalSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ConditionalSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ConditionalSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                ConditionalSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteralSourceRanges {
    pub base: AstNodeSourceRanges,
}

impl FunctionLiteralSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new() };
        this.base.vptr = &raw const FUNCTION_LITERAL_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::function_literal_marker_range()
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Body) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteralSourceRangesVtable {
    pub destroy: unsafe fn(*mut FunctionLiteralSourceRanges),
    pub delete: unsafe fn(*mut FunctionLiteralSourceRanges),
    pub get_range: unsafe fn(*mut FunctionLiteralSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut FunctionLiteralSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut FunctionLiteralSourceRanges),
}

pub static FUNCTION_LITERAL_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<FunctionLiteralSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionLiteralSourceRangesVtable {
            destroy: FunctionLiteralSourceRanges::destroy,
            delete: |p0| unsafe {
                FunctionLiteralSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<FunctionLiteralSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                FunctionLiteralSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                FunctionLiteralSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_range: SourceRange,
    pub else_range: SourceRange,
    pub has_continuation: bool,
}

impl IfStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), then_range, else_range, has_continuation: true };
        this.base.vptr = &raw const IF_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            SourceRangeKind::Else => (*this).else_range,
            SourceRangeKind::Then => (*this).then_range,
            SourceRangeKind::Continuation => {
                if !(*this).has_continuation {
                    return SourceRange::empty();
                }
                let trailing_range = if (*this).else_range.is_empty() {
                    &raw mut (*this).then_range
                } else {
                    &raw mut (*this).else_range
                } as *const SourceRange;
                SourceRange::continuation_of(*trailing_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Then | SourceRangeKind::Else | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { (*this).has_continuation = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut IfStatementSourceRanges),
    pub delete: unsafe fn(*mut IfStatementSourceRanges),
    pub get_range: unsafe fn(*mut IfStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut IfStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut IfStatementSourceRanges),
}

pub static IF_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<IfStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IfStatementSourceRangesVtable {
            destroy: IfStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                IfStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IfStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                IfStatementSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                IfStatementSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: IfStatementSourceRanges::remove_continuation_range,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range: SourceRange,
    pub has_continuation: bool,
}

impl IterationStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range, has_continuation: true };
        this.base.vptr = &raw const ITERATION_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            SourceRangeKind::Body => (*this).body_range,
            SourceRangeKind::Continuation => {
                if !(*this).has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of((*this).body_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Body | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { (*this).has_continuation = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut IterationStatementSourceRanges),
    pub delete: unsafe fn(*mut IterationStatementSourceRanges),
    pub get_range: unsafe fn(*mut IterationStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut IterationStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut IterationStatementSourceRanges),
}

pub static ITERATION_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<IterationStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IterationStatementSourceRangesVtable {
            destroy: IterationStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                IterationStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<IterationStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                IterationStatementSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                IterationStatementSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: IterationStatementSourceRanges::remove_continuation_range,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

impl JumpStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ContinuationSourceRanges::destroy(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const JUMP_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut JumpStatementSourceRanges),
    pub delete: unsafe fn(*mut JumpStatementSourceRanges),
    pub get_range: unsafe fn(*mut JumpStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut JumpStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut JumpStatementSourceRanges),
}

pub static JUMP_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<JumpStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpStatementSourceRangesVtable {
            destroy: JumpStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                JumpStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<JumpStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            remove_continuation_range: |p0| unsafe {
                ContinuationSourceRanges::remove_continuation_range(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub ranges: ZoneVector<SourceRange>,
}

impl NaryOperationSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, range: *const SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), ranges: ZoneVector::<SourceRange>::new(zone) };
        this.base.vptr = &raw const NARY_OPERATION_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        Self::add_range(&raw mut this, range);
        this
    }

    #[inline]
    pub unsafe fn get_range_at_index(this: *mut Self, index: usize) -> SourceRange {
        *ZoneVector::<SourceRange>::index(&raw mut (*this).ranges, index)
    }

    #[inline]
    pub unsafe fn add_range(this: *mut Self, range: *const SourceRange) {
        ZoneVector::<SourceRange>::push_back(&raw mut (*this).ranges, range);
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange { unreachable!() }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationSourceRangesVtable {
    pub destroy: unsafe fn(*mut NaryOperationSourceRanges),
    pub delete: unsafe fn(*mut NaryOperationSourceRanges),
    pub get_range: unsafe fn(*mut NaryOperationSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut NaryOperationSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut NaryOperationSourceRanges),
}

pub static NARY_OPERATION_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<NaryOperationSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NaryOperationSourceRangesVtable {
            destroy: NaryOperationSourceRanges::destroy,
            delete: |p0| unsafe {
                NaryOperationSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<NaryOperationSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                NaryOperationSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                NaryOperationSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range: SourceRange,
}

impl ExpressionSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range };
        this.base.vptr = &raw const EXPRESSION_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).right_range }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Right) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSourceRangesVtable {
    pub destroy: unsafe fn(*mut ExpressionSourceRanges),
    pub delete: unsafe fn(*mut ExpressionSourceRanges),
    pub get_range: unsafe fn(*mut ExpressionSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut ExpressionSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut ExpressionSourceRanges),
}

pub static EXPRESSION_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<ExpressionSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionSourceRangesVtable {
            destroy: ExpressionSourceRanges::destroy,
            delete: |p0| unsafe {
                ExpressionSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ExpressionSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ExpressionSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                ExpressionSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: |p0| unsafe {
                AstNodeSourceRanges::remove_continuation_range(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendSourceRanges {
    pub base: ContinuationSourceRanges,
}

impl SuspendSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ContinuationSourceRanges::destroy(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const SUSPEND_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendSourceRangesVtable {
    pub destroy: unsafe fn(*mut SuspendSourceRanges),
    pub delete: unsafe fn(*mut SuspendSourceRanges),
    pub get_range: unsafe fn(*mut SuspendSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut SuspendSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut SuspendSourceRanges),
}

pub static SUSPEND_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<SuspendSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SuspendSourceRangesVtable {
            destroy: SuspendSourceRanges::destroy,
            delete: |p0| unsafe {
                SuspendSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<SuspendSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            remove_continuation_range: |p0| unsafe {
                ContinuationSourceRanges::remove_continuation_range(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

impl SwitchStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ContinuationSourceRanges::destroy(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const SWITCH_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut SwitchStatementSourceRanges),
    pub delete: unsafe fn(*mut SwitchStatementSourceRanges),
    pub get_range: unsafe fn(*mut SwitchStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut SwitchStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut SwitchStatementSourceRanges),
}

pub static SWITCH_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<SwitchStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SwitchStatementSourceRangesVtable {
            destroy: SwitchStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                SwitchStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<SwitchStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            remove_continuation_range: |p0| unsafe {
                ContinuationSourceRanges::remove_continuation_range(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSourceRanges {
    pub base: ContinuationSourceRanges,
}

impl ThrowSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ContinuationSourceRanges::destroy(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const THROW_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSourceRangesVtable {
    pub destroy: unsafe fn(*mut ThrowSourceRanges),
    pub delete: unsafe fn(*mut ThrowSourceRanges),
    pub get_range: unsafe fn(*mut ThrowSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut ThrowSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut ThrowSourceRanges),
}

pub static THROW_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<ThrowSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThrowSourceRangesVtable {
            destroy: ThrowSourceRanges::destroy,
            delete: |p0| unsafe {
                ThrowSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ThrowSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                ContinuationSourceRanges::get_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            has_range: |p0, p1| unsafe {
                ContinuationSourceRanges::has_range(
                    p0 as *mut ContinuationSourceRanges,
                    SourceRangeKind::source_range_kind(p1),
                )
            },
            remove_continuation_range: |p0| unsafe {
                ContinuationSourceRanges::remove_continuation_range(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub catch_range: SourceRange,
    pub has_continuation: bool,
}

impl TryCatchStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(catch_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), catch_range, has_continuation: true };
        this.base.vptr = &raw const TRY_CATCH_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            SourceRangeKind::Catch => (*this).catch_range,
            SourceRangeKind::Continuation => {
                if !(*this).has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of((*this).catch_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Catch | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { (*this).has_continuation = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut TryCatchStatementSourceRanges),
    pub delete: unsafe fn(*mut TryCatchStatementSourceRanges),
    pub get_range: unsafe fn(*mut TryCatchStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut TryCatchStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut TryCatchStatementSourceRanges),
}

pub static TRY_CATCH_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<TryCatchStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryCatchStatementSourceRangesVtable {
            destroy: TryCatchStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                TryCatchStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TryCatchStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                TryCatchStatementSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                TryCatchStatementSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: TryCatchStatementSourceRanges::remove_continuation_range,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub finally_range: SourceRange,
    pub has_continuation: bool,
}

impl TryFinallyStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AstNodeSourceRanges::destroy(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(finally_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), finally_range, has_continuation: true };
        this.base.vptr = &raw const TRY_FINALLY_STATEMENT_SOURCE_RANGES_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_range(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            SourceRangeKind::Finally => (*this).finally_range,
            SourceRangeKind::Continuation => {
                if !(*this).has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of((*this).finally_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(this: *mut Self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Finally | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(this: *mut Self) { (*this).has_continuation = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatementSourceRangesVtable {
    pub destroy: unsafe fn(*mut TryFinallyStatementSourceRanges),
    pub delete: unsafe fn(*mut TryFinallyStatementSourceRanges),
    pub get_range: unsafe fn(*mut TryFinallyStatementSourceRanges, i32) -> SourceRange,
    pub has_range: unsafe fn(*mut TryFinallyStatementSourceRanges, i32) -> bool,
    pub remove_continuation_range: unsafe fn(*mut TryFinallyStatementSourceRanges),
}

pub static TRY_FINALLY_STATEMENT_SOURCE_RANGES_VTABLE: rt::Const<(rt::VTable<TryFinallyStatementSourceRangesVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryFinallyStatementSourceRangesVtable {
            destroy: TryFinallyStatementSourceRanges::destroy,
            delete: |p0| unsafe {
                TryFinallyStatementSourceRanges::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<TryFinallyStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                TryFinallyStatementSourceRanges::get_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            has_range: |p0, p1| unsafe {
                TryFinallyStatementSourceRanges::has_range(p0, SourceRangeKind::source_range_kind(p1))
            },
            remove_continuation_range: TryFinallyStatementSourceRanges::remove_continuation_range,
        },
    },));

/// Maps ast node pointers to associated source ranges. The parser creates these
/// mappings and the bytecode generator consumes them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeMap {
    pub map: ZoneMap<*mut ZoneObject, *mut AstNodeSourceRanges>,
}

impl SourceRangeMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        <ZoneMap<*mut ZoneObject, *mut AstNodeSourceRanges>>::construct(&raw mut (*this).map, zone);
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, node: *mut ZoneObject) -> *mut AstNodeSourceRanges {
        let it = MapAstNodeSourceRanges::find(&raw mut (*this).map.base, &raw const node);
        if eq::<*mut ZoneObject, *mut AstNodeSourceRanges, TreeNodeAstNodeSourceRanges>(
            it,
            MapAstNodeSourceRanges::end(&raw mut (*this).map.base),
        ) {
            return std::ptr::null_mut::<AstNodeSourceRanges>();
        }
        (*__map_iterator::<TreeIteratorAstNodeSourceRanges>::arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn insert_iteration_statement(
        this: *mut Self,
        mut node: *mut IterationStatement,
        mut ranges: *mut IterationStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut IterationStatement,
            *mut IterationStatementSourceRanges,
            *mut *mut IterationStatement,
            *mut *mut IterationStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_try_finally_statement(
        this: *mut Self,
        mut node: *mut TryFinallyStatement,
        mut ranges: *mut TryFinallyStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut TryFinallyStatement,
            *mut TryFinallyStatementSourceRanges,
            *mut *mut TryFinallyStatement,
            *mut *mut TryFinallyStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_try_catch_statement(
        this: *mut Self,
        mut node: *mut TryCatchStatement,
        mut ranges: *mut TryCatchStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut TryCatchStatement,
            *mut TryCatchStatementSourceRanges,
            *mut *mut TryCatchStatement,
            *mut *mut TryCatchStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_throw(this: *mut Self, mut node: *mut Throw, mut ranges: *mut ThrowSourceRanges) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut Throw,
            *mut ThrowSourceRanges,
            *mut *mut Throw,
            *mut *mut ThrowSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_if_statement(
        this: *mut Self,
        mut node: *mut IfStatement,
        mut ranges: *mut IfStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut IfStatement,
            *mut IfStatementSourceRanges,
            *mut *mut IfStatement,
            *mut *mut IfStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_conditional_chain(
        this: *mut Self,
        mut node: *mut ConditionalChain,
        mut ranges: *mut ConditionalChainSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut ConditionalChain,
            *mut ConditionalChainSourceRanges,
            *mut *mut ConditionalChain,
            *mut *mut ConditionalChainSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_nary_operation(
        this: *mut Self,
        mut node: *mut NaryOperation,
        mut ranges: *mut NaryOperationSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut NaryOperation,
            *mut NaryOperationSourceRanges,
            *mut *mut NaryOperation,
            *mut *mut NaryOperationSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_binary_operation(
        this: *mut Self,
        mut node: *mut BinaryOperation,
        mut ranges: *mut BinaryOperationSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut BinaryOperation,
            *mut BinaryOperationSourceRanges,
            *mut *mut BinaryOperation,
            *mut *mut BinaryOperationSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_switch_statement(
        this: *mut Self,
        mut node: *mut SwitchStatement,
        mut ranges: *mut SwitchStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut SwitchStatement,
            *mut SwitchStatementSourceRanges,
            *mut *mut SwitchStatement,
            *mut *mut SwitchStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_suspend(this: *mut Self, mut node: *mut Suspend, mut ranges: *mut SuspendSourceRanges) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut Suspend,
            *mut SuspendSourceRanges,
            *mut *mut Suspend,
            *mut *mut SuspendSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_function_literal(
        this: *mut Self,
        mut node: *mut FunctionLiteral,
        mut ranges: *mut FunctionLiteralSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut FunctionLiteral,
            *mut FunctionLiteralSourceRanges,
            *mut *mut FunctionLiteral,
            *mut *mut FunctionLiteralSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, mut node: *mut Block, mut ranges: *mut BlockSourceRanges) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut Block,
            *mut BlockSourceRanges,
            *mut *mut Block,
            *mut *mut BlockSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_conditional(
        this: *mut Self,
        mut node: *mut Conditional,
        mut ranges: *mut ConditionalSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut Conditional,
            *mut ConditionalSourceRanges,
            *mut *mut Conditional,
            *mut *mut ConditionalSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_jump_statement(
        this: *mut Self,
        mut node: *mut JumpStatement,
        mut ranges: *mut JumpStatementSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut JumpStatement,
            *mut JumpStatementSourceRanges,
            *mut *mut JumpStatement,
            *mut *mut JumpStatementSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_expression(
        this: *mut Self,
        mut node: *mut Expression,
        mut ranges: *mut ExpressionSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut Expression,
            *mut ExpressionSourceRanges,
            *mut *mut Expression,
            *mut *mut ExpressionSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn insert_case_clause(
        this: *mut Self,
        mut node: *mut CaseClause,
        mut ranges: *mut CaseClauseSourceRanges,
    ) {
        MapAstNodeSourceRanges::emplace_2::<
            *mut CaseClause,
            *mut CaseClauseSourceRanges,
            *mut *mut CaseClause,
            *mut *mut CaseClauseSourceRanges,
        >(&raw mut (*this).map.base, &raw mut node, &raw mut ranges);
    }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, zone: *mut Zone);
}

impl Construct for SourceRangeMap {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { SourceRangeMap::construct(this, zone) }
}
