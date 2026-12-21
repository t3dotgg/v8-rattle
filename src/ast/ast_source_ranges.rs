// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-source-ranges.h

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::map::eq;
use crate::src::ast::ast::{
    BinaryOperation, Block, CaseClause, Conditional, ConditionalChain, Expression, FunctionLiteral, IfStatement,
    IterationStatement, JumpStatement, NaryOperation, Suspend, SwitchStatement, Throw, TryCatchStatement,
    TryFinallyStatement,
};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneMap, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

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

rt::forward!(SourceRange as New: new() -> Self = Self::new);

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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Body as i32 || number > Self::Then as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstNodeSourceRanges {
    pub vptr: Ptr<rt::Table>,
}

impl AstNodeSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(AST_NODE_SOURCE_RANGES_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        ((*self.p().cast::<Ptr<AstNodeSourceRangesVtable>>()).get_range)(self.p().raw(), kind as i32)
    }

    #[inline(always)]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
        ((*self.p().cast::<Ptr<AstNodeSourceRangesVtable>>()).has_range)(self.p().raw(), kind as i32)
    }

    #[inline(always)]
    pub unsafe fn dyn_remove_continuation_range(&self) {
        ((*self.p().cast::<Ptr<AstNodeSourceRangesVtable>>()).remove_continuation_range)(self.p().raw())
    }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) { unreachable!() }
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
        type_info: ptr::null(),
        slots: AstNodeSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AstNodeSourceRanges>());
            },
            get_range: |p0, p1| rt::pure_virtual(),
            has_range: |p0, p1| rt::pure_virtual(),
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

rt::derives!(AstNodeSourceRanges as ZoneObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range: SourceRange,
}

rt::derives!(BinaryOperationSourceRanges, base: AstNodeSourceRanges);

impl BinaryOperationSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range };
        this.vptr = Ptr::new(rt::table!(BINARY_OPERATION_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    // DCHECK(has_range(kind));
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange { self.right_range }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Right) }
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
        type_info: ptr::null(),
        slots: BinaryOperationSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BinaryOperationSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinuationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub continuation_position: i32,
}

rt::derives!(ContinuationSourceRanges, base: AstNodeSourceRanges);

impl ContinuationSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), continuation_position };
        this.vptr = Ptr::new(rt::table!(CONTINUATION_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    // DCHECK(has_range(kind));
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::open_ended(self.continuation_position)
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Continuation) }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) {
        rt::dcheck!(self.has_range(SourceRangeKind::Continuation));
        self.m().continuation_position = NO_SOURCE_POSITION;
    }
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
        type_info: ptr::null(),
        slots: ContinuationSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ContinuationSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockSourceRanges {
    pub base: ContinuationSourceRanges,
}

rt::derives!(BlockSourceRanges, base: ContinuationSourceRanges);

impl BlockSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { ContinuationSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.vptr = Ptr::new(rt::table!(BLOCK_SOURCE_RANGES_VTABLE));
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
        type_info: ptr::null(),
        slots: BlockSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BlockSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).get_range(SourceRangeKind::from_raw(p1))
            },
            has_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).has_range(SourceRangeKind::from_raw(p1))
            },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseClauseSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range: SourceRange,
}

rt::derives!(CaseClauseSourceRanges, base: AstNodeSourceRanges);

impl CaseClauseSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range };
        this.vptr = Ptr::new(rt::table!(CASE_CLAUSE_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    // DCHECK(has_range(kind));
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange { self.body_range }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Body) }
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
        type_info: ptr::null(),
        slots: CaseClauseSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CaseClauseSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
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

rt::derives!(ConditionalChainSourceRanges, base: AstNodeSourceRanges);

impl ConditionalChainSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            base: AstNodeSourceRanges::new(),
            then_ranges: ZoneVector::new(zone),
            else_ranges: ZoneVector::new(zone),
        };
        this.vptr = Ptr::new(rt::table!(CONDITIONAL_CHAIN_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range_at_index(&self, kind: SourceRangeKind, index: usize) -> SourceRange {
        if matches!(kind, SourceRangeKind::Then) {
            // DCHECK_LT(index, then_ranges.size());
            return *self.then_ranges.index_mut(index);
        }
        rt::dcheck!(matches!(kind, SourceRangeKind::Else));
        // DCHECK_LT(index, else_ranges.size());
        *self.else_ranges.index_mut(index)
    }

    #[inline]
    pub unsafe fn add_then_ranges(&self, range: Ptr<SourceRange>) { self.then_ranges.push_back_copy(range); }

    #[inline]
    pub unsafe fn add_else_range(&self, else_range: Ptr<SourceRange>) { self.else_ranges.push_back_copy(else_range); }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange { unreachable!() }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { false }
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
        type_info: ptr::null(),
        slots: ConditionalChainSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ConditionalChainSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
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

rt::derives!(ConditionalSourceRanges, base: AstNodeSourceRanges);

impl ConditionalSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), then_range, else_range };
        this.vptr = Ptr::new(rt::table!(CONDITIONAL_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        rt::dcheck!(self.has_range(kind));
        match kind {
            SourceRangeKind::Then => self.then_range,
            SourceRangeKind::Else => self.else_range,
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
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
        type_info: ptr::null(),
        slots: ConditionalSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ConditionalSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLiteralSourceRanges {
    pub base: AstNodeSourceRanges,
}

rt::derives!(FunctionLiteralSourceRanges, base: AstNodeSourceRanges);

impl FunctionLiteralSourceRanges {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new() };
        this.vptr = Ptr::new(rt::table!(FUNCTION_LITERAL_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    // DCHECK(has_range(kind));
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        SourceRange::function_literal_marker_range()
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Body) }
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
        type_info: ptr::null(),
        slots: FunctionLiteralSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<FunctionLiteralSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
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

rt::derives!(IfStatementSourceRanges, base: AstNodeSourceRanges);

impl IfStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(then_range: SourceRange, else_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), then_range, else_range, has_continuation: true };
        this.vptr = Ptr::new(rt::table!(IF_STATEMENT_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        rt::dcheck!(self.has_range(kind));
        match kind {
            SourceRangeKind::Else => self.else_range,
            SourceRangeKind::Then => self.then_range,
            SourceRangeKind::Continuation => {
                if !self.has_continuation {
                    return SourceRange::empty();
                }
                let trailing_range: Ptr<SourceRange> =
                    if self.else_range.is_empty() { self.then_range.p() } else { self.else_range.p() };
                SourceRange::continuation_of(*trailing_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Then | SourceRangeKind::Else | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) {
        rt::dcheck!(self.has_range(SourceRangeKind::Continuation));
        self.m().has_continuation = false;
    }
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
        type_info: ptr::null(),
        slots: IfStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<IfStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub body_range: SourceRange,
    pub has_continuation: bool,
}

rt::derives!(IterationStatementSourceRanges, base: AstNodeSourceRanges);

impl IterationStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(body_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), body_range, has_continuation: true };
        this.vptr = Ptr::new(rt::table!(ITERATION_STATEMENT_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        rt::dcheck!(self.has_range(kind));
        match kind {
            SourceRangeKind::Body => self.body_range,
            SourceRangeKind::Continuation => {
                if !self.has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of(self.body_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Body | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) {
        rt::dcheck!(self.has_range(SourceRangeKind::Continuation));
        self.m().has_continuation = false;
    }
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
        type_info: ptr::null(),
        slots: IterationStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<IterationStatementSourceRanges>(),
                );
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

rt::derives!(JumpStatementSourceRanges, base: ContinuationSourceRanges);

impl JumpStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { ContinuationSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.vptr = Ptr::new(rt::table!(JUMP_STATEMENT_SOURCE_RANGES_VTABLE));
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
        type_info: ptr::null(),
        slots: JumpStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<JumpStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).get_range(SourceRangeKind::from_raw(p1))
            },
            has_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).has_range(SourceRangeKind::from_raw(p1))
            },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryOperationSourceRanges {
    pub base: AstNodeSourceRanges,
    pub ranges: ZoneVector<SourceRange>,
}

rt::derives!(NaryOperationSourceRanges, base: AstNodeSourceRanges);

impl NaryOperationSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, range: Ptr<SourceRange>) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), ranges: ZoneVector::new(zone) };
        this.vptr = Ptr::new(rt::table!(NARY_OPERATION_SOURCE_RANGES_VTABLE));
        this.add_range(range);
        this
    }

    #[inline]
    // DCHECK(index < ranges.size());
    pub unsafe fn get_range_at_index(&self, index: usize) -> SourceRange { *self.ranges.index_mut(index) }

    #[inline]
    pub unsafe fn add_range(&self, range: Ptr<SourceRange>) { self.ranges.push_back_copy(range); }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange { unreachable!() }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { false }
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
        type_info: ptr::null(),
        slots: NaryOperationSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<NaryOperationSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSourceRanges {
    pub base: AstNodeSourceRanges,
    pub right_range: SourceRange,
}

rt::derives!(ExpressionSourceRanges, base: AstNodeSourceRanges);

impl ExpressionSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(right_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), right_range };
        this.vptr = Ptr::new(rt::table!(EXPRESSION_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    // DCHECK(has_range(kind));
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange { self.right_range }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool { matches!(kind, SourceRangeKind::Right) }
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
        type_info: ptr::null(),
        slots: ExpressionSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ExpressionSourceRanges>());
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut AstNodeSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendSourceRanges {
    pub base: ContinuationSourceRanges,
}

rt::derives!(SuspendSourceRanges, base: ContinuationSourceRanges);

impl SuspendSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { ContinuationSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.vptr = Ptr::new(rt::table!(SUSPEND_SOURCE_RANGES_VTABLE));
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
        type_info: ptr::null(),
        slots: SuspendSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<SuspendSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).get_range(SourceRangeKind::from_raw(p1))
            },
            has_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).has_range(SourceRangeKind::from_raw(p1))
            },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatementSourceRanges {
    pub base: ContinuationSourceRanges,
}

rt::derives!(SwitchStatementSourceRanges, base: ContinuationSourceRanges);

impl SwitchStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { ContinuationSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.vptr = Ptr::new(rt::table!(SWITCH_STATEMENT_SOURCE_RANGES_VTABLE));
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
        type_info: ptr::null(),
        slots: SwitchStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<SwitchStatementSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).get_range(SourceRangeKind::from_raw(p1))
            },
            has_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).has_range(SourceRangeKind::from_raw(p1))
            },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).remove_continuation_range()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowSourceRanges {
    pub base: ContinuationSourceRanges,
}

rt::derives!(ThrowSourceRanges, base: ContinuationSourceRanges);

impl ThrowSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { ContinuationSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(continuation_position: i32) -> Self {
        let mut this = Self { base: ContinuationSourceRanges::new(continuation_position) };
        this.vptr = Ptr::new(rt::table!(THROW_SOURCE_RANGES_VTABLE));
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
        type_info: ptr::null(),
        slots: ThrowSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ThrowSourceRanges>());
            },
            get_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).get_range(SourceRangeKind::from_raw(p1))
            },
            has_range: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).has_range(SourceRangeKind::from_raw(p1))
            },
            remove_continuation_range: |p0| unsafe {
                Ptr::new(p0 as *mut ContinuationSourceRanges).remove_continuation_range()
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

rt::derives!(TryCatchStatementSourceRanges, base: AstNodeSourceRanges);

impl TryCatchStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(catch_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), catch_range, has_continuation: true };
        this.vptr = Ptr::new(rt::table!(TRY_CATCH_STATEMENT_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        rt::dcheck!(self.has_range(kind));
        match kind {
            SourceRangeKind::Catch => self.catch_range,
            SourceRangeKind::Continuation => {
                if !self.has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of(self.catch_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Catch | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) {
        rt::dcheck!(self.has_range(SourceRangeKind::Continuation));
        self.m().has_continuation = false;
    }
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
        type_info: ptr::null(),
        slots: TryCatchStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<TryCatchStatementSourceRanges>(),
                );
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFinallyStatementSourceRanges {
    pub base: AstNodeSourceRanges,
    pub finally_range: SourceRange,
    pub has_continuation: bool,
}

rt::derives!(TryFinallyStatementSourceRanges, base: AstNodeSourceRanges);

impl TryFinallyStatementSourceRanges {
    #[inline]
    pub unsafe fn destroy(&self) { AstNodeSourceRanges::destroy(self); }

    #[inline]
    pub unsafe fn new(finally_range: SourceRange) -> Self {
        let mut this = Self { base: AstNodeSourceRanges::new(), finally_range, has_continuation: true };
        this.vptr = Ptr::new(rt::table!(TRY_FINALLY_STATEMENT_SOURCE_RANGES_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_range(&self, kind: SourceRangeKind) -> SourceRange {
        rt::dcheck!(self.has_range(kind));
        match kind {
            SourceRangeKind::Finally => self.finally_range,
            SourceRangeKind::Continuation => {
                if !self.has_continuation {
                    return SourceRange::empty();
                }
                SourceRange::continuation_of(self.finally_range, NO_SOURCE_POSITION)
            }
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn has_range(&self, kind: SourceRangeKind) -> bool {
        matches!(kind, SourceRangeKind::Finally | SourceRangeKind::Continuation)
    }

    #[inline]
    pub unsafe fn remove_continuation_range(&self) {
        rt::dcheck!(self.has_range(SourceRangeKind::Continuation));
        self.m().has_continuation = false;
    }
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
        type_info: ptr::null(),
        slots: TryFinallyStatementSourceRangesVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<TryFinallyStatementSourceRanges>(),
                );
            },
            get_range: |p0, p1| unsafe { (*p0).get_range(SourceRangeKind::from_raw(p1)) },
            has_range: |p0, p1| unsafe { (*p0).has_range(SourceRangeKind::from_raw(p1)) },
            remove_continuation_range: |p0| unsafe { (*p0).remove_continuation_range() },
        },
    },));

/// Maps ast node pointers to associated source ranges. The parser creates these
/// mappings and the bytecode generator consumes them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeMap {
    pub map: ZoneMap<Ptr<ZoneObject>, Ptr<AstNodeSourceRanges>>,
}

impl SourceRangeMap {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.map.construct(zone); }

    #[inline]
    pub unsafe fn find(&self, node: Ptr<ZoneObject>) -> Ptr<AstNodeSourceRanges> {
        let it = self.map.find_mut(node.p());
        if eq(it, self.map.end_mut()) {
            return Ptr::null();
        }
        it.arrow().second
    }

    #[inline]
    pub unsafe fn insert_iteration_statement(
        &self,
        mut node: Ptr<IterationStatement>,
        mut ranges: Ptr<IterationStatementSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<IterationStatement>>, Ptr<IterationStatement>, IterationStatementSourceRanges, Ptr<IterationStatementSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_try_finally_statement(
        &self,
        mut node: Ptr<TryFinallyStatement>,
        mut ranges: Ptr<TryFinallyStatementSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<TryFinallyStatement>>, Ptr<TryFinallyStatement>, TryFinallyStatementSourceRanges, Ptr<TryFinallyStatementSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_try_catch_statement(
        &self,
        mut node: Ptr<TryCatchStatement>,
        mut ranges: Ptr<TryCatchStatementSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<TryCatchStatement>>, Ptr<TryCatchStatement>, TryCatchStatementSourceRanges, Ptr<TryCatchStatementSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_throw(&self, mut node: Ptr<Throw>, mut ranges: Ptr<ThrowSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map
            .emplace::<Ptr<Ptr<Throw>>, Ptr<Throw>, ThrowSourceRanges, Ptr<ThrowSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_if_statement(&self, mut node: Ptr<IfStatement>, mut ranges: Ptr<IfStatementSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map
            .emplace::<Ptr<Ptr<IfStatement>>, Ptr<IfStatement>, IfStatementSourceRanges, Ptr<IfStatementSourceRanges>>(
                node.p(),
                ranges.p(),
            );
    }

    #[inline]
    pub unsafe fn insert_conditional_chain(
        &self,
        mut node: Ptr<ConditionalChain>,
        mut ranges: Ptr<ConditionalChainSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<ConditionalChain>>, Ptr<ConditionalChain>, ConditionalChainSourceRanges, Ptr<ConditionalChainSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_nary_operation(
        &self,
        mut node: Ptr<NaryOperation>,
        mut ranges: Ptr<NaryOperationSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<NaryOperation>>, Ptr<NaryOperation>, NaryOperationSourceRanges, Ptr<NaryOperationSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_binary_operation(
        &self,
        mut node: Ptr<BinaryOperation>,
        mut ranges: Ptr<BinaryOperationSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<BinaryOperation>>, Ptr<BinaryOperation>, BinaryOperationSourceRanges, Ptr<BinaryOperationSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_switch_statement(
        &self,
        mut node: Ptr<SwitchStatement>,
        mut ranges: Ptr<SwitchStatementSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<SwitchStatement>>, Ptr<SwitchStatement>, SwitchStatementSourceRanges, Ptr<SwitchStatementSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_suspend(&self, mut node: Ptr<Suspend>, mut ranges: Ptr<SuspendSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<Suspend>>, Ptr<Suspend>, SuspendSourceRanges, Ptr<SuspendSourceRanges>>(
            node.p(),
            ranges.p(),
        );
    }

    #[inline]
    pub unsafe fn insert_function_literal(
        &self,
        mut node: Ptr<FunctionLiteral>,
        mut ranges: Ptr<FunctionLiteralSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<FunctionLiteral>>, Ptr<FunctionLiteral>, FunctionLiteralSourceRanges, Ptr<FunctionLiteralSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert(&self, mut node: Ptr<Block>, mut ranges: Ptr<BlockSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map
            .emplace::<Ptr<Ptr<Block>>, Ptr<Block>, BlockSourceRanges, Ptr<BlockSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_conditional(&self, mut node: Ptr<Conditional>, mut ranges: Ptr<ConditionalSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map
            .emplace::<Ptr<Ptr<Conditional>>, Ptr<Conditional>, ConditionalSourceRanges, Ptr<ConditionalSourceRanges>>(
                node.p(),
                ranges.p(),
            );
    }

    #[inline]
    pub unsafe fn insert_jump_statement(
        &self,
        mut node: Ptr<JumpStatement>,
        mut ranges: Ptr<JumpStatementSourceRanges>,
    ) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<JumpStatement>>, Ptr<JumpStatement>, JumpStatementSourceRanges, Ptr<JumpStatementSourceRanges>>(node.p(), ranges.p());
    }

    #[inline]
    pub unsafe fn insert_expression(&self, mut node: Ptr<Expression>, mut ranges: Ptr<ExpressionSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<Expression>>, Ptr<Expression>, ExpressionSourceRanges, Ptr<ExpressionSourceRanges>>(
            node.p(),
            ranges.p(),
        );
    }

    #[inline]
    pub unsafe fn insert_case_clause(&self, mut node: Ptr<CaseClause>, mut ranges: Ptr<CaseClauseSourceRanges>) {
        rt::dcheck!(!node.is_null());
        self.map.emplace::<Ptr<Ptr<CaseClause>>, Ptr<CaseClause>, CaseClauseSourceRanges, Ptr<CaseClauseSourceRanges>>(
            node.p(),
            ranges.p(),
        );
    }
}
