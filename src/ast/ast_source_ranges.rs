// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-source-ranges.h

use crate::lib::__tree::{__tree_iterator_914e, __tree_node_3bdf};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_ZoneObject_ptr_ba08};
use crate::src::ast::ast::{
    BinaryOperation, Block, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneVector, internal_ZoneMap_b5bd3};

/// Specifies a range within the source code. {start} is 0-based and inclusive,
/// {end} is 0-based and exclusive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRange {
    pub start: i32,
    pub end: i32,
}
const _: () = assert!(SourceRange::kFunctionLiteralSourcePosition == kNoSourcePosition - 1);

impl SourceRange {
    #[inline]
    pub unsafe fn new() -> Self { Self::new_i32(kNoSourcePosition, kNoSourcePosition) }

    #[inline]
    pub unsafe fn new_i32(start: i32, end: i32) -> Self { Self { start, end } }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.start == kNoSourcePosition }

    #[inline]
    pub unsafe fn Empty() -> Self { Self::new() }

    #[inline]
    pub unsafe fn OpenEnded(start: i32) -> Self { Self::new_i32(start, kNoSourcePosition) }

    #[inline]
    pub unsafe fn ContinuationOf(that: Self, end: i32) -> Self {
        if that.IsEmpty() { Self::Empty() } else { Self::new_i32(that.end, end) }
    }

    pub const kFunctionLiteralSourcePosition: i32 = -2;

    /// Source ranges associated with a function literal do not contain real
    /// source positions; instead, they are created with special marker values.
    /// These are later recognized and rewritten during processing in
    /// Coverage::Collect().
    #[inline]
    pub unsafe fn FunctionLiteralMarkerRange() -> Self {
        Self::new_i32(Self::kFunctionLiteralSourcePosition, Self::kFunctionLiteralSourcePosition)
    }
}

pub type SourceRangeKind = i32;
pub mod source_range_kind {
    pub const kBody: i32 = 0;
    pub const kCatch: i32 = 1;
    pub const kContinuation: i32 = 2;
    pub const kElse: i32 = 3;
    pub const kFinally: i32 = 4;
    pub const kRight: i32 = 5;
    pub const kThen: i32 = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeSourceRanges_vtable {
    pub destroy: unsafe fn(*mut AstNodeSourceRanges),
    pub delete: unsafe fn(*mut AstNodeSourceRanges),
    pub GetRange: unsafe fn(*mut AstNodeSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut AstNodeSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut AstNodeSourceRanges),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeSourceRanges {
    pub vptr: *const rt::Table,
}

pub static AstNodeSourceRanges_VTABLE: rt::Const<(rt::VTable<AstNodeSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AstNodeSourceRanges_vtable {
            destroy: AstNodeSourceRanges::dtor,
            delete: |p0| unsafe {
                AstNodeSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<AstNodeSourceRanges>());
            },
            GetRange: |p0, p1| rt::pure_virtual(),
            HasRange: |p0, p1| rt::pure_virtual(),
            RemoveContinuationRange: AstNodeSourceRanges::RemoveContinuationRange,
        },
    },));

impl AstNodeSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AstNodeSourceRanges_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range_: SourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationSourceRanges_vtable {
    pub destroy: unsafe fn(*mut BinaryOperationSourceRanges),
    pub delete: unsafe fn(*mut BinaryOperationSourceRanges),
    pub GetRange: unsafe fn(*mut BinaryOperationSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut BinaryOperationSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut BinaryOperationSourceRanges),
}

pub static BinaryOperationSourceRanges_VTABLE: rt::Const<(rt::VTable<BinaryOperationSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BinaryOperationSourceRanges_vtable {
            destroy: BinaryOperationSourceRanges::dtor,
            delete: |p0| unsafe {
                BinaryOperationSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BinaryOperationSourceRanges>());
            },
            GetRange: BinaryOperationSourceRanges::GetRange,
            HasRange: BinaryOperationSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl BinaryOperationSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range_: right_range };
        this.base.vptr = &raw const BinaryOperationSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).right_range_ }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { kind == source_range_kind::kRight }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub continuation_position_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationSourceRanges_vtable {
    pub destroy: unsafe fn(*mut ContinuationSourceRanges),
    pub delete: unsafe fn(*mut ContinuationSourceRanges),
    pub GetRange: unsafe fn(*mut ContinuationSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut ContinuationSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut ContinuationSourceRanges),
}

pub static ContinuationSourceRanges_VTABLE: rt::Const<(rt::VTable<ContinuationSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContinuationSourceRanges_vtable {
            destroy: ContinuationSourceRanges::dtor,
            delete: |p0| unsafe {
                ContinuationSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ContinuationSourceRanges>());
            },
            GetRange: ContinuationSourceRanges::GetRange,
            HasRange: ContinuationSourceRanges::HasRange,
            RemoveContinuationRange: ContinuationSourceRanges::RemoveContinuationRange,
        },
    },));

impl ContinuationSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), continuation_position_: continuation_position };
        this.base.vptr = &raw const ContinuationSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::OpenEnded((*this).continuation_position_)
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { kind == source_range_kind::kContinuation }

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { (*this).continuation_position_ = kNoSourcePosition; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockSourceRanges {
    pub base: ContinuationSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockSourceRanges_vtable {
    pub destroy: unsafe fn(*mut BlockSourceRanges),
    pub delete: unsafe fn(*mut BlockSourceRanges),
    pub GetRange: unsafe fn(*mut BlockSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut BlockSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut BlockSourceRanges),
}

pub static BlockSourceRanges_VTABLE: rt::Const<(rt::VTable<BlockSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BlockSourceRanges_vtable {
            destroy: BlockSourceRanges::dtor,
            delete: |p0| unsafe {
                BlockSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BlockSourceRanges>());
            },
            GetRange: |p0, p1| unsafe { ContinuationSourceRanges::GetRange(p0 as *mut ContinuationSourceRanges, p1) },
            HasRange: |p0, p1| unsafe { ContinuationSourceRanges::HasRange(p0 as *mut ContinuationSourceRanges, p1) },
            RemoveContinuationRange: |p0| unsafe {
                ContinuationSourceRanges::RemoveContinuationRange(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

impl BlockSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContinuationSourceRanges::dtor(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const BlockSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClauseSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range_: SourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClauseSourceRanges_vtable {
    pub destroy: unsafe fn(*mut CaseClauseSourceRanges),
    pub delete: unsafe fn(*mut CaseClauseSourceRanges),
    pub GetRange: unsafe fn(*mut CaseClauseSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut CaseClauseSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut CaseClauseSourceRanges),
}

pub static CaseClauseSourceRanges_VTABLE: rt::Const<(rt::VTable<CaseClauseSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CaseClauseSourceRanges_vtable {
            destroy: CaseClauseSourceRanges::dtor,
            delete: |p0| unsafe {
                CaseClauseSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CaseClauseSourceRanges>());
            },
            GetRange: CaseClauseSourceRanges::GetRange,
            HasRange: CaseClauseSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl CaseClauseSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range_: body_range };
        this.base.vptr = &raw const CaseClauseSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).body_range_ }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { kind == source_range_kind::kBody }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_ranges_: ZoneVector<SourceRange>,
    pub else_ranges_: ZoneVector<SourceRange>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalChainSourceRanges_vtable {
    pub destroy: unsafe fn(*mut ConditionalChainSourceRanges),
    pub delete: unsafe fn(*mut ConditionalChainSourceRanges),
    pub GetRange: unsafe fn(*mut ConditionalChainSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut ConditionalChainSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut ConditionalChainSourceRanges),
}

pub static ConditionalChainSourceRanges_VTABLE: rt::Const<(rt::VTable<ConditionalChainSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalChainSourceRanges_vtable {
            destroy: ConditionalChainSourceRanges::dtor,
            delete: |p0| unsafe {
                ConditionalChainSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ConditionalChainSourceRanges>());
            },
            GetRange: ConditionalChainSourceRanges::GetRange,
            HasRange: ConditionalChainSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl ConditionalChainSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self {
            base: AstNodeSourceRanges::new(),
            then_ranges_: ZoneVector::<SourceRange>::new(zone),
            else_ranges_: ZoneVector::<SourceRange>::new(zone),
        };
        this.base.vptr = &raw const ConditionalChainSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRangeAtIndex(this: *mut Self, kind: SourceRangeKind, index: usize) -> SourceRange {
        if kind == source_range_kind::kThen {
            return *ZoneVector::<SourceRange>::op_index(&raw mut (*this).then_ranges_, index);
        }
        *ZoneVector::<SourceRange>::op_index(&raw mut (*this).else_ranges_, index)
    }

    #[inline]
    pub unsafe fn AddThenRanges(this: *mut Self, range: *const SourceRange) {
        ZoneVector::<SourceRange>::internal_push_back_T_8c5cf(&raw mut (*this).then_ranges_, range);
    }

    #[inline]
    pub unsafe fn AddElseRange(this: *mut Self, else_range: *const SourceRange) {
        ZoneVector::<SourceRange>::internal_push_back_T_8c5cf(&raw mut (*this).else_ranges_, else_range);
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_range_: SourceRange,
    pub else_range_: SourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSourceRanges_vtable {
    pub destroy: unsafe fn(*mut ConditionalSourceRanges),
    pub delete: unsafe fn(*mut ConditionalSourceRanges),
    pub GetRange: unsafe fn(*mut ConditionalSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut ConditionalSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut ConditionalSourceRanges),
}

pub static ConditionalSourceRanges_VTABLE: rt::Const<(rt::VTable<ConditionalSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSourceRanges_vtable {
            destroy: ConditionalSourceRanges::dtor,
            delete: |p0| unsafe {
                ConditionalSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ConditionalSourceRanges>());
            },
            GetRange: ConditionalSourceRanges::GetRange,
            HasRange: ConditionalSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl ConditionalSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), then_range_: then_range, else_range_: else_range };
        this.base.vptr = &raw const ConditionalSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            source_range_kind::kThen => (*this).then_range_,
            source_range_kind::kElse => (*this).else_range_,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool {
        kind == source_range_kind::kThen || kind == source_range_kind::kElse
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteralSourceRanges {
    pub base: AstNodeSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteralSourceRanges_vtable {
    pub destroy: unsafe fn(*mut FunctionLiteralSourceRanges),
    pub delete: unsafe fn(*mut FunctionLiteralSourceRanges),
    pub GetRange: unsafe fn(*mut FunctionLiteralSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut FunctionLiteralSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut FunctionLiteralSourceRanges),
}

pub static FunctionLiteralSourceRanges_VTABLE: rt::Const<(rt::VTable<FunctionLiteralSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionLiteralSourceRanges_vtable {
            destroy: FunctionLiteralSourceRanges::dtor,
            delete: |p0| unsafe {
                FunctionLiteralSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<FunctionLiteralSourceRanges>());
            },
            GetRange: FunctionLiteralSourceRanges::GetRange,
            HasRange: FunctionLiteralSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl FunctionLiteralSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new() };
        this.base.vptr = &raw const FunctionLiteralSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::FunctionLiteralMarkerRange()
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { kind == source_range_kind::kBody }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub then_range_: SourceRange,
    pub else_range_: SourceRange,
    pub has_continuation_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut IfStatementSourceRanges),
    pub delete: unsafe fn(*mut IfStatementSourceRanges),
    pub GetRange: unsafe fn(*mut IfStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut IfStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut IfStatementSourceRanges),
}

pub static IfStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<IfStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IfStatementSourceRanges_vtable {
            destroy: IfStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                IfStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<IfStatementSourceRanges>());
            },
            GetRange: IfStatementSourceRanges::GetRange,
            HasRange: IfStatementSourceRanges::HasRange,
            RemoveContinuationRange: IfStatementSourceRanges::RemoveContinuationRange,
        },
    },));

impl IfStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self {
            base: AstNodeSourceRanges::new(),
            then_range_: then_range,
            else_range_: else_range,
            has_continuation_: true,
        };
        this.base.vptr = &raw const IfStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            source_range_kind::kElse => (*this).else_range_,
            source_range_kind::kThen => (*this).then_range_,
            source_range_kind::kContinuation => {
                if !(*this).has_continuation_ {
                    return SourceRange::Empty();
                }
                let trailing_range = if (*this).else_range_.IsEmpty() {
                    &raw mut (*this).then_range_
                } else {
                    &raw mut (*this).else_range_
                } as *const SourceRange;
                SourceRange::ContinuationOf(*trailing_range, kNoSourcePosition)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool {
        kind == source_range_kind::kThen || kind == source_range_kind::kElse || kind == source_range_kind::kContinuation
    }

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { (*this).has_continuation_ = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range_: SourceRange,
    pub has_continuation_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut IterationStatementSourceRanges),
    pub delete: unsafe fn(*mut IterationStatementSourceRanges),
    pub GetRange: unsafe fn(*mut IterationStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut IterationStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut IterationStatementSourceRanges),
}

pub static IterationStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<IterationStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IterationStatementSourceRanges_vtable {
            destroy: IterationStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                IterationStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<IterationStatementSourceRanges>());
            },
            GetRange: IterationStatementSourceRanges::GetRange,
            HasRange: IterationStatementSourceRanges::HasRange,
            RemoveContinuationRange: IterationStatementSourceRanges::RemoveContinuationRange,
        },
    },));

impl IterationStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range_: body_range, has_continuation_: true };
        this.base.vptr = &raw const IterationStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            source_range_kind::kBody => (*this).body_range_,
            source_range_kind::kContinuation => {
                if !(*this).has_continuation_ {
                    return SourceRange::Empty();
                }
                SourceRange::ContinuationOf((*this).body_range_, kNoSourcePosition)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool {
        kind == source_range_kind::kBody || kind == source_range_kind::kContinuation
    }

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { (*this).has_continuation_ = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut JumpStatementSourceRanges),
    pub delete: unsafe fn(*mut JumpStatementSourceRanges),
    pub GetRange: unsafe fn(*mut JumpStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut JumpStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut JumpStatementSourceRanges),
}

pub static JumpStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<JumpStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpStatementSourceRanges_vtable {
            destroy: JumpStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                JumpStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JumpStatementSourceRanges>());
            },
            GetRange: |p0, p1| unsafe { ContinuationSourceRanges::GetRange(p0 as *mut ContinuationSourceRanges, p1) },
            HasRange: |p0, p1| unsafe { ContinuationSourceRanges::HasRange(p0 as *mut ContinuationSourceRanges, p1) },
            RemoveContinuationRange: |p0| unsafe {
                ContinuationSourceRanges::RemoveContinuationRange(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

impl JumpStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContinuationSourceRanges::dtor(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const JumpStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub ranges_: ZoneVector<SourceRange>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationSourceRanges_vtable {
    pub destroy: unsafe fn(*mut NaryOperationSourceRanges),
    pub delete: unsafe fn(*mut NaryOperationSourceRanges),
    pub GetRange: unsafe fn(*mut NaryOperationSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut NaryOperationSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut NaryOperationSourceRanges),
}

pub static NaryOperationSourceRanges_VTABLE: rt::Const<(rt::VTable<NaryOperationSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NaryOperationSourceRanges_vtable {
            destroy: NaryOperationSourceRanges::dtor,
            delete: |p0| unsafe {
                NaryOperationSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<NaryOperationSourceRanges>());
            },
            GetRange: NaryOperationSourceRanges::GetRange,
            HasRange: NaryOperationSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl NaryOperationSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, range: *const SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), ranges_: ZoneVector::<SourceRange>::new(zone) };
        this.base.vptr = &raw const NaryOperationSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        Self::AddRange(&raw mut this, range);
        this
    }

    #[inline]
    pub unsafe fn GetRangeAtIndex(this: *mut Self, index: usize) -> SourceRange {
        *ZoneVector::<SourceRange>::op_index(&raw mut (*this).ranges_, index)
    }

    #[inline]
    pub unsafe fn AddRange(this: *mut Self, range: *const SourceRange) {
        ZoneVector::<SourceRange>::internal_push_back_T_8c5cf(&raw mut (*this).ranges_, range);
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range_: SourceRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSourceRanges_vtable {
    pub destroy: unsafe fn(*mut ExpressionSourceRanges),
    pub delete: unsafe fn(*mut ExpressionSourceRanges),
    pub GetRange: unsafe fn(*mut ExpressionSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut ExpressionSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut ExpressionSourceRanges),
}

pub static ExpressionSourceRanges_VTABLE: rt::Const<(rt::VTable<ExpressionSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionSourceRanges_vtable {
            destroy: ExpressionSourceRanges::dtor,
            delete: |p0| unsafe {
                ExpressionSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ExpressionSourceRanges>());
            },
            GetRange: ExpressionSourceRanges::GetRange,
            HasRange: ExpressionSourceRanges::HasRange,
            RemoveContinuationRange: |p0| unsafe {
                AstNodeSourceRanges::RemoveContinuationRange(p0 as *mut AstNodeSourceRanges)
            },
        },
    },));

impl ExpressionSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range_: right_range };
        this.base.vptr = &raw const ExpressionSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange { (*this).right_range_ }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool { kind == source_range_kind::kRight }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendSourceRanges {
    pub base: ContinuationSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendSourceRanges_vtable {
    pub destroy: unsafe fn(*mut SuspendSourceRanges),
    pub delete: unsafe fn(*mut SuspendSourceRanges),
    pub GetRange: unsafe fn(*mut SuspendSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut SuspendSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut SuspendSourceRanges),
}

pub static SuspendSourceRanges_VTABLE: rt::Const<(rt::VTable<SuspendSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SuspendSourceRanges_vtable {
            destroy: SuspendSourceRanges::dtor,
            delete: |p0| unsafe {
                SuspendSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<SuspendSourceRanges>());
            },
            GetRange: |p0, p1| unsafe { ContinuationSourceRanges::GetRange(p0 as *mut ContinuationSourceRanges, p1) },
            HasRange: |p0, p1| unsafe { ContinuationSourceRanges::HasRange(p0 as *mut ContinuationSourceRanges, p1) },
            RemoveContinuationRange: |p0| unsafe {
                ContinuationSourceRanges::RemoveContinuationRange(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

impl SuspendSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContinuationSourceRanges::dtor(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const SuspendSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut SwitchStatementSourceRanges),
    pub delete: unsafe fn(*mut SwitchStatementSourceRanges),
    pub GetRange: unsafe fn(*mut SwitchStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut SwitchStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut SwitchStatementSourceRanges),
}

pub static SwitchStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<SwitchStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SwitchStatementSourceRanges_vtable {
            destroy: SwitchStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                SwitchStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<SwitchStatementSourceRanges>());
            },
            GetRange: |p0, p1| unsafe { ContinuationSourceRanges::GetRange(p0 as *mut ContinuationSourceRanges, p1) },
            HasRange: |p0, p1| unsafe { ContinuationSourceRanges::HasRange(p0 as *mut ContinuationSourceRanges, p1) },
            RemoveContinuationRange: |p0| unsafe {
                ContinuationSourceRanges::RemoveContinuationRange(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

impl SwitchStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContinuationSourceRanges::dtor(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const SwitchStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSourceRanges {
    pub base: ContinuationSourceRanges,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSourceRanges_vtable {
    pub destroy: unsafe fn(*mut ThrowSourceRanges),
    pub delete: unsafe fn(*mut ThrowSourceRanges),
    pub GetRange: unsafe fn(*mut ThrowSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut ThrowSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut ThrowSourceRanges),
}

pub static ThrowSourceRanges_VTABLE: rt::Const<(rt::VTable<ThrowSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThrowSourceRanges_vtable {
            destroy: ThrowSourceRanges::dtor,
            delete: |p0| unsafe {
                ThrowSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ThrowSourceRanges>());
            },
            GetRange: |p0, p1| unsafe { ContinuationSourceRanges::GetRange(p0 as *mut ContinuationSourceRanges, p1) },
            HasRange: |p0, p1| unsafe { ContinuationSourceRanges::HasRange(p0 as *mut ContinuationSourceRanges, p1) },
            RemoveContinuationRange: |p0| unsafe {
                ContinuationSourceRanges::RemoveContinuationRange(p0 as *mut ContinuationSourceRanges)
            },
        },
    },));

impl ThrowSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ContinuationSourceRanges::dtor(this as *mut ContinuationSourceRanges); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.base.base.vptr = &raw const ThrowSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub catch_range_: SourceRange,
    pub has_continuation_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatchStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut TryCatchStatementSourceRanges),
    pub delete: unsafe fn(*mut TryCatchStatementSourceRanges),
    pub GetRange: unsafe fn(*mut TryCatchStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut TryCatchStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut TryCatchStatementSourceRanges),
}

pub static TryCatchStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<TryCatchStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryCatchStatementSourceRanges_vtable {
            destroy: TryCatchStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                TryCatchStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<TryCatchStatementSourceRanges>());
            },
            GetRange: TryCatchStatementSourceRanges::GetRange,
            HasRange: TryCatchStatementSourceRanges::HasRange,
            RemoveContinuationRange: TryCatchStatementSourceRanges::RemoveContinuationRange,
        },
    },));

impl TryCatchStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(catch_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), catch_range_: catch_range, has_continuation_: true };
        this.base.vptr = &raw const TryCatchStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            source_range_kind::kCatch => (*this).catch_range_,
            source_range_kind::kContinuation => {
                if !(*this).has_continuation_ {
                    return SourceRange::Empty();
                }
                SourceRange::ContinuationOf((*this).catch_range_, kNoSourcePosition)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool {
        kind == source_range_kind::kCatch || kind == source_range_kind::kContinuation
    }

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { (*this).has_continuation_ = false; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub finally_range_: SourceRange,
    pub has_continuation_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatementSourceRanges_vtable {
    pub destroy: unsafe fn(*mut TryFinallyStatementSourceRanges),
    pub delete: unsafe fn(*mut TryFinallyStatementSourceRanges),
    pub GetRange: unsafe fn(*mut TryFinallyStatementSourceRanges, SourceRangeKind) -> SourceRange,
    pub HasRange: unsafe fn(*mut TryFinallyStatementSourceRanges, SourceRangeKind) -> bool,
    pub RemoveContinuationRange: unsafe fn(*mut TryFinallyStatementSourceRanges),
}

pub static TryFinallyStatementSourceRanges_VTABLE: rt::Const<(rt::VTable<TryFinallyStatementSourceRanges_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TryFinallyStatementSourceRanges_vtable {
            destroy: TryFinallyStatementSourceRanges::dtor,
            delete: |p0| unsafe {
                TryFinallyStatementSourceRanges::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<TryFinallyStatementSourceRanges>());
            },
            GetRange: TryFinallyStatementSourceRanges::GetRange,
            HasRange: TryFinallyStatementSourceRanges::HasRange,
            RemoveContinuationRange: TryFinallyStatementSourceRanges::RemoveContinuationRange,
        },
    },));

impl TryFinallyStatementSourceRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AstNodeSourceRanges::dtor(this as *mut AstNodeSourceRanges); }

    #[inline]
    pub unsafe fn new(finally_range: SourceRange) -> Self {
        let mut this =
            Self { base: AstNodeSourceRanges::new(), finally_range_: finally_range, has_continuation_: true };
        this.base.vptr = &raw const TryFinallyStatementSourceRanges_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetRange(this: *mut Self, kind: SourceRangeKind) -> SourceRange {
        match kind {
            source_range_kind::kFinally => (*this).finally_range_,
            source_range_kind::kContinuation => {
                if !(*this).has_continuation_ {
                    return SourceRange::Empty();
                }
                SourceRange::ContinuationOf((*this).finally_range_, kNoSourcePosition)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn HasRange(this: *mut Self, kind: SourceRangeKind) -> bool {
        kind == source_range_kind::kFinally || kind == source_range_kind::kContinuation
    }

    #[inline]
    pub unsafe fn RemoveContinuationRange(this: *mut Self) { (*this).has_continuation_ = false; }
}

/// Maps ast node pointers to associated source ranges. The parser creates these
/// mappings and the bytecode generator consumes them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeMap {
    pub map_: internal_ZoneMap_b5bd3<*mut ZoneObject, *mut AstNodeSourceRanges>,
}

impl SourceRangeMap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        <internal_ZoneMap_b5bd3<*mut ZoneObject, *mut AstNodeSourceRanges>>::ctor(&raw mut (*this).map_, zone);
    }

    #[inline]
    pub unsafe fn Find(this: *mut Self, node: *mut ZoneObject) -> *mut AstNodeSourceRanges {
        let it = map_ZoneObject_ptr_ba08::find(&raw mut (*this).map_.base, &raw const node);
        if __Cr_op_eq_T_T_414b9::<*mut ZoneObject, *mut AstNodeSourceRanges, __tree_node_3bdf>(
            it,
            map_ZoneObject_ptr_ba08::end(&raw mut (*this).map_.base),
        ) {
            return std::ptr::null_mut::<AstNodeSourceRanges>();
        }
        (*__map_iterator::<__tree_iterator_914e>::__Cr_op_arrow_const_f7497(&raw const it)).second
    }

    #[inline]
    pub unsafe fn Insert_IterationStatement_ptr(
        this: *mut Self,
        mut node: *mut IterationStatement,
        mut ranges: *mut IterationStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<IterationStatement, IterationStatementSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_TryFinallyStatement_ptr(
        this: *mut Self,
        mut node: *mut TryFinallyStatement,
        mut ranges: *mut TryFinallyStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<TryFinallyStatement, TryFinallyStatementSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_TryCatchStatement_ptr(
        this: *mut Self,
        mut node: *mut TryCatchStatement,
        mut ranges: *mut TryCatchStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<TryCatchStatement, TryCatchStatementSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_Throw_ptr(this: *mut Self, mut node: *mut Throw, mut ranges: *mut ThrowSourceRanges) {
        map_ZoneObject_ptr_ba08::emplace_Throw_ptr_ref_b099(&raw mut (*this).map_.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn Insert_IfStatement_ptr(
        this: *mut Self,
        mut node: *mut IfStatement,
        mut ranges: *mut IfStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<IfStatement, IfStatementSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_ConditionalChain_ptr(
        this: *mut Self,
        mut node: *mut ConditionalChain,
        mut ranges: *mut ConditionalChainSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<ConditionalChain, ConditionalChainSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_NaryOperation_ptr(
        this: *mut Self,
        mut node: *mut NaryOperation,
        mut ranges: *mut NaryOperationSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<NaryOperation, NaryOperationSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_BinaryOperation_ptr(
        this: *mut Self,
        mut node: *mut BinaryOperation,
        mut ranges: *mut BinaryOperationSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<BinaryOperation, BinaryOperationSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_SwitchStatement_ptr(
        this: *mut Self,
        mut node: *mut SwitchStatement,
        mut ranges: *mut SwitchStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::emplace_eff8(&raw mut (*this).map_.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn Insert_Suspend_ptr(this: *mut Self, mut node: *mut Suspend, mut ranges: *mut SuspendSourceRanges) {
        map_ZoneObject_ptr_ba08::emplace_Suspend_ptr_ref_726b(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_FunctionLiteral_ptr(
        this: *mut Self,
        mut node: *mut FunctionLiteral,
        mut ranges: *mut FunctionLiteralSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<FunctionLiteral, FunctionLiteralSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert(this: *mut Self, mut node: *mut Block, mut ranges: *mut BlockSourceRanges) {
        map_ZoneObject_ptr_ba08::emplace_Block_ptr_ref_6f61(&raw mut (*this).map_.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn Insert_Conditional_ptr(
        this: *mut Self,
        mut node: *mut Conditional,
        mut ranges: *mut ConditionalSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<Conditional, ConditionalSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_JumpStatement_ptr(
        this: *mut Self,
        mut node: *mut JumpStatement,
        mut ranges: *mut JumpStatementSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::emplace_c4aa(&raw mut (*this).map_.base, &raw mut node, &raw mut ranges);
    }

    #[inline]
    pub unsafe fn Insert_Expression_ptr(
        this: *mut Self,
        mut node: *mut Expression,
        mut ranges: *mut ExpressionSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<Expression, ExpressionSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }

    #[inline]
    pub unsafe fn Insert_CaseClause_ptr(
        this: *mut Self,
        mut node: *mut CaseClause,
        mut ranges: *mut CaseClauseSourceRanges,
    ) {
        map_ZoneObject_ptr_ba08::__Cr_emplace_T_T_1185_818ff::<CaseClause, CaseClauseSourceRanges>(
            &raw mut (*this).map_.base,
            &raw mut node,
            &raw mut ranges,
        );
    }
}
