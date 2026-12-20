// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/arena.cc, experimental/redline/fast/arena.h

use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    op_ne_e5ec, reverse_iterator___wrap_iter_Destructor_ptr,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Destructor, vector_Segment};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, CatchClause,
    ChainExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement,
    DebuggerStatement, DoWhileStatement, EmptyStatement, ExpressionStatement, ForInStatement, ForOfStatement,
    ForStatement, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement,
    LogicalExpression, MemberExpression, MetaProperty, MethodDefinition, NativeCallExpression, NewExpression,
    NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program, Property,
    PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, StaticBlock,
    StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral,
    ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration,
    VariableDeclarator, WhileStatement, WithStatement, YieldExpression,
};
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;
use crate::src::copies::lib::__vector::vector::vector_i8_ptr;

// Segments of kSegmentSize released by dead arenas, kept for reuse by the
// thread that freed them. Bounded so that a thread which only frees (e.g. the
// coordinator evicting corpus programs) cannot hoard memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentPool {
    pub free_: vector_i8_ptr,
}

impl SegmentPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { free_: vector_i8_ptr::new() } }

    pub const kMaxSegments: usize = 64;

    #[inline]
    pub unsafe fn Take(this: *mut Self) -> *mut i8 {
        if vector_i8_ptr::empty(&raw const (*this).free_) {
            return rt::operator_new(size_of::<[i8; 65536]>()) as *mut i8;
        }
        let segment = *vector_i8_ptr::back(&raw mut (*this).free_);
        vector_i8_ptr::pop_back(&raw mut (*this).free_);
        segment
    }

    #[inline]
    pub unsafe fn Give(this: *mut Self, segment: *mut i8) {
        if vector_i8_ptr::size(&raw const (*this).free_) >= Self::kMaxSegments {
            if !segment.is_null() {
                rt::operator_delete(segment as *mut rt::c_void);
            }
            return;
        }
        vector_i8_ptr::__Cr_push_back_i8_ptr_ref_d501b(&raw mut (*this).free_, &raw const segment);
    }
}

pub unsafe fn ThreadPool() -> *mut SegmentPool {
    // Deliberately leaked: an arena with static storage duration may be
    // destroyed after the thread's thread_local objects, and must still find
    // a live pool. Threads are long-lived in redline, so nothing accumulates.
    if !*ThreadPool_pool_guard.p() {
        *ThreadPool_pool.p() =
            rt::new_at(rt::operator_new(size_of::<SegmentPool>()) as *mut SegmentPool, SegmentPool::new());
        *ThreadPool_pool_guard.p() = true;
    }
    *ThreadPool_pool.p()
}

// Deliberately leaked: an arena with static storage duration may be
// destroyed after the thread's thread_local objects, and must still find
// a live pool. Threads are long-lived in redline, so nothing accumulates.
rt::thread_local! { pub static ThreadPool_pool: *mut SegmentPool; }

rt::thread_local! { pub static ThreadPool_pool_guard: bool; }

impl Arena {
    pub unsafe fn dtor(this: *mut Self) {
        let mut it = vector_Destructor::rbegin(&raw mut (*this).destructors_);
        while {
            let a_2 = vector_Destructor::rend(&raw mut (*this).destructors_);
            op_ne_e5ec(it, a_2)
        } {
            rt::known((*it.op_arrow()).destroy)((*it.op_arrow()).object);
            reverse_iterator___wrap_iter_Destructor_ptr::op_inc(&raw mut it);
        }
        for segment in rt::each(
            vector_Segment::begin(&raw mut (*this).segments_).__i_,
            vector_Segment::end(&raw mut (*this).segments_).__i_,
        ) {
            if (*segment).size == Self::kSegmentSize {
                SegmentPool::Give(ThreadPool(), (*segment).memory);
            } else if !(*segment).memory.is_null() {
                rt::operator_delete((*segment).memory as *mut rt::c_void);
            }
        }
        vector_Destructor::dtor(&raw mut (*this).destructors_);
        vector_Segment::dtor(&raw mut (*this).segments_);
    }

    pub unsafe fn Allocate(this: *mut Self, mut size: usize, alignment: usize) -> *mut rt::c_void {
        if size == 0 {
            size = 1;
        }
        let mut aligned: usize =
            ((*this).cursor_ as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        if (*this).cursor_.is_null() || aligned.wrapping_add(size) > (*this).limit_ as usize {
            let mut segment = Arena_Segment { memory: std::ptr::null_mut::<i8>(), size: 0 };
            if size.wrapping_add(alignment) <= Self::kSegmentSize {
                segment = Arena_Segment { memory: SegmentPool::Take(ThreadPool()), size: Self::kSegmentSize };
            } else {
                let n_1 = size.wrapping_add(alignment);
                segment = Arena_Segment {
                    memory: rt::operator_new(rt::array_size::<i8>(n_1, 0)) as *mut i8,
                    size: size.wrapping_add(alignment),
                };
            }
            vector_Segment::push_back(&raw mut (*this).segments_, &raw const segment);
            (*this).cursor_ = segment.memory;
            (*this).limit_ = (*this).cursor_.add(segment.size);
            aligned = ((*this).cursor_ as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        }
        // Pointer arithmetic on an aligned bump allocator: the alignment is
        // computed on the integer value of the cursor, so the round-trip through
        // uintptr_t is intentional.
        (*this).cursor_ = aligned.wrapping_add(size) as *mut i8;
        (*this).bytes_allocated_ = (*this).bytes_allocated_.wrapping_add(size);
        aligned as *mut rt::c_void
    }

    pub unsafe fn CopyString(this: *mut Self, text: string_view) -> string_view {
        if text.__Cr_empty_const_13357() {
            return string_view::__Cr_new_41bb1();
        }
        let memory = Self::Allocate(this, text.__Cr_size_const_ed89c(), 1) as *mut i8;
        memcpy(
            memory as *mut rt::c_void,
            text.__Cr_data_const_6cc5d() as *const rt::c_void,
            text.__Cr_size_const_ed89c(),
        );
        string_view::new_i8_ptr_usize(memory, text.__Cr_size_const_ed89c())
    }
}

// A bump allocator owning every node of one program. Objects allocated here
// live as long as the arena; objects with non-trivial destructors are
// destroyed when the arena dies (in reverse allocation order). Mutators are
// therefore free to detach subtrees and forget about them.
//
// Memory comes in fixed-size segments that are recycled through a per-thread
// pool (see arena.cc): a fuzzing worker creates and drops thousands of trees
// per second, and with the pool a tree costs bump allocation only, no trips
// to malloc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena {
    pub segments_: vector_Segment,
    pub destructors_: vector_Destructor,
    pub cursor_: *mut i8,
    pub limit_: *mut i8,
    pub bytes_allocated_: usize,
}

impl Arena {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            segments_: vector_Segment::new(),
            destructors_: vector_Destructor::new(),
            cursor_: std::ptr::null_mut::<i8>(),
            limit_: std::ptr::null_mut::<i8>(),
            bytes_allocated_: 0,
        }
    }

    #[inline]
    pub unsafe fn New_ArrayExpression_405f(this: *mut Self, args: *const ArrayExpression) -> *mut ArrayExpression {
        let memory = Self::Allocate(this, size_of::<ArrayExpression>(), align_of::<ArrayExpression>());
        let object: *mut ArrayExpression = memory as *mut ArrayExpression;
        ArrayExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ArrayExpression_405f_Lambda::to_fn(&Arena_New_ArrayExpression_405f_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ArrayExpression(this: *mut Self) -> *mut ArrayExpression {
        let memory = Self::Allocate(this, size_of::<ArrayExpression>(), align_of::<ArrayExpression>());
        let object: *mut ArrayExpression = rt::new_at(memory as *mut ArrayExpression, ArrayExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ArrayExpression_Lambda::to_fn(&Arena_New_ArrayExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ArrayPattern_ArrayPattern_ref(this: *mut Self, args: *const ArrayPattern) -> *mut ArrayPattern {
        let memory = Self::Allocate(this, size_of::<ArrayPattern>(), align_of::<ArrayPattern>());
        let object: *mut ArrayPattern = memory as *mut ArrayPattern;
        ArrayPattern::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ArrayPattern_ArrayPattern_ref_Lambda::to_fn(
                    &Arena_New_ArrayPattern_ArrayPattern_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ArrayPattern(this: *mut Self) -> *mut ArrayPattern {
        let memory = Self::Allocate(this, size_of::<ArrayPattern>(), align_of::<ArrayPattern>());
        let object: *mut ArrayPattern = rt::new_at(memory as *mut ArrayPattern, ArrayPattern::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ArrayPattern_Lambda::to_fn(&Arena_New_ArrayPattern_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_b6d2(this: *mut Self, args: *const ArrowFunctionExpression) -> *mut ArrowFunctionExpression {
        let memory = Self::Allocate(this, size_of::<ArrowFunctionExpression>(), align_of::<ArrowFunctionExpression>());
        let object: *mut ArrowFunctionExpression = memory as *mut ArrowFunctionExpression;
        ArrowFunctionExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_b6d2_Lambda::to_fn(&Arena_New_b6d2_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ArrowFunctionExpression(this: *mut Self) -> *mut ArrowFunctionExpression {
        let memory = Self::Allocate(this, size_of::<ArrowFunctionExpression>(), align_of::<ArrowFunctionExpression>());
        let object: *mut ArrowFunctionExpression =
            rt::new_at(memory as *mut ArrowFunctionExpression, ArrowFunctionExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ArrowFunctionExpression_Lambda::to_fn(&Arena_New_ArrowFunctionExpression_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_d22b(this: *mut Self, args: *const AssignmentExpression) -> *mut AssignmentExpression {
        let memory = Self::Allocate(this, size_of::<AssignmentExpression>(), align_of::<AssignmentExpression>());
        let object: *mut AssignmentExpression = rt::new_at(memory as *mut AssignmentExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_AssignmentExpression(this: *mut Self) -> *mut AssignmentExpression {
        let memory = Self::Allocate(this, size_of::<AssignmentExpression>(), align_of::<AssignmentExpression>());
        let object: *mut AssignmentExpression =
            rt::new_at(memory as *mut AssignmentExpression, AssignmentExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_87f8(this: *mut Self, args: *const AssignmentPattern) -> *mut AssignmentPattern {
        let memory = Self::Allocate(this, size_of::<AssignmentPattern>(), align_of::<AssignmentPattern>());
        let object: *mut AssignmentPattern = rt::new_at(memory as *mut AssignmentPattern, *args);
        object
    }

    #[inline]
    pub unsafe fn New_AssignmentPattern(this: *mut Self) -> *mut AssignmentPattern {
        let memory = Self::Allocate(this, size_of::<AssignmentPattern>(), align_of::<AssignmentPattern>());
        let object: *mut AssignmentPattern = rt::new_at(memory as *mut AssignmentPattern, AssignmentPattern::new());
        object
    }

    #[inline]
    pub unsafe fn New_AwaitExpression_4e65(this: *mut Self, args: *const AwaitExpression) -> *mut AwaitExpression {
        let memory = Self::Allocate(this, size_of::<AwaitExpression>(), align_of::<AwaitExpression>());
        let object: *mut AwaitExpression = rt::new_at(memory as *mut AwaitExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_AwaitExpression(this: *mut Self) -> *mut AwaitExpression {
        let memory = Self::Allocate(this, size_of::<AwaitExpression>(), align_of::<AwaitExpression>());
        let object: *mut AwaitExpression = rt::new_at(memory as *mut AwaitExpression, AwaitExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_BigIntLiteral_BigIntLiteral_ref(
        this: *mut Self,
        args: *const BigIntLiteral,
    ) -> *mut BigIntLiteral {
        let memory = Self::Allocate(this, size_of::<BigIntLiteral>(), align_of::<BigIntLiteral>());
        let object: *mut BigIntLiteral = rt::new_at(memory as *mut BigIntLiteral, *args);
        object
    }

    #[inline]
    pub unsafe fn New_BigIntLiteral(this: *mut Self) -> *mut BigIntLiteral {
        let memory = Self::Allocate(this, size_of::<BigIntLiteral>(), align_of::<BigIntLiteral>());
        let object: *mut BigIntLiteral = rt::new_at(memory as *mut BigIntLiteral, BigIntLiteral::new());
        object
    }

    #[inline]
    pub unsafe fn New_BinaryExpression_fdf2(this: *mut Self, args: *const BinaryExpression) -> *mut BinaryExpression {
        let memory = Self::Allocate(this, size_of::<BinaryExpression>(), align_of::<BinaryExpression>());
        let object: *mut BinaryExpression = rt::new_at(memory as *mut BinaryExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_BinaryExpression(this: *mut Self) -> *mut BinaryExpression {
        let memory = Self::Allocate(this, size_of::<BinaryExpression>(), align_of::<BinaryExpression>());
        let object: *mut BinaryExpression = rt::new_at(memory as *mut BinaryExpression, BinaryExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_BlockStatement_1de5(this: *mut Self, args: *const BlockStatement) -> *mut BlockStatement {
        let memory = Self::Allocate(this, size_of::<BlockStatement>(), align_of::<BlockStatement>());
        let object: *mut BlockStatement = memory as *mut BlockStatement;
        BlockStatement::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_BlockStatement_1de5_Lambda::to_fn(&Arena_New_BlockStatement_1de5_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_BlockStatement(this: *mut Self) -> *mut BlockStatement {
        let memory = Self::Allocate(this, size_of::<BlockStatement>(), align_of::<BlockStatement>());
        let object: *mut BlockStatement = rt::new_at(memory as *mut BlockStatement, BlockStatement::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_BlockStatement_Lambda::to_fn(&Arena_New_BlockStatement_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_BooleanLiteral_85ce(this: *mut Self, args: *const BooleanLiteral) -> *mut BooleanLiteral {
        let memory = Self::Allocate(this, size_of::<BooleanLiteral>(), align_of::<BooleanLiteral>());
        let object: *mut BooleanLiteral = rt::new_at(memory as *mut BooleanLiteral, *args);
        object
    }

    #[inline]
    pub unsafe fn New_BooleanLiteral(this: *mut Self) -> *mut BooleanLiteral {
        let memory = Self::Allocate(this, size_of::<BooleanLiteral>(), align_of::<BooleanLiteral>());
        let object: *mut BooleanLiteral = rt::new_at(memory as *mut BooleanLiteral, BooleanLiteral::new());
        object
    }

    #[inline]
    pub unsafe fn New_BreakStatement_3583(this: *mut Self, args: *const BreakStatement) -> *mut BreakStatement {
        let memory = Self::Allocate(this, size_of::<BreakStatement>(), align_of::<BreakStatement>());
        let object: *mut BreakStatement = rt::new_at(memory as *mut BreakStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_BreakStatement(this: *mut Self) -> *mut BreakStatement {
        let memory = Self::Allocate(this, size_of::<BreakStatement>(), align_of::<BreakStatement>());
        let object: *mut BreakStatement = rt::new_at(memory as *mut BreakStatement, BreakStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_CallExpression_ff1c(this: *mut Self, args: *const CallExpression) -> *mut CallExpression {
        let memory = Self::Allocate(this, size_of::<CallExpression>(), align_of::<CallExpression>());
        let object: *mut CallExpression = memory as *mut CallExpression;
        CallExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_CallExpression_ff1c_Lambda::to_fn(&Arena_New_CallExpression_ff1c_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_CallExpression(this: *mut Self) -> *mut CallExpression {
        let memory = Self::Allocate(this, size_of::<CallExpression>(), align_of::<CallExpression>());
        let object: *mut CallExpression = rt::new_at(memory as *mut CallExpression, CallExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_CallExpression_Lambda::to_fn(&Arena_New_CallExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_CatchClause_CatchClause_ref(this: *mut Self, args: *const CatchClause) -> *mut CatchClause {
        let memory = Self::Allocate(this, size_of::<CatchClause>(), align_of::<CatchClause>());
        let object: *mut CatchClause = rt::new_at(memory as *mut CatchClause, *args);
        object
    }

    #[inline]
    pub unsafe fn New_CatchClause(this: *mut Self) -> *mut CatchClause {
        let memory = Self::Allocate(this, size_of::<CatchClause>(), align_of::<CatchClause>());
        let object: *mut CatchClause = rt::new_at(memory as *mut CatchClause, CatchClause::new());
        object
    }

    #[inline]
    pub unsafe fn New_ChainExpression_1786(this: *mut Self, args: *const ChainExpression) -> *mut ChainExpression {
        let memory = Self::Allocate(this, size_of::<ChainExpression>(), align_of::<ChainExpression>());
        let object: *mut ChainExpression = rt::new_at(memory as *mut ChainExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ChainExpression(this: *mut Self) -> *mut ChainExpression {
        let memory = Self::Allocate(this, size_of::<ChainExpression>(), align_of::<ChainExpression>());
        let object: *mut ChainExpression = rt::new_at(memory as *mut ChainExpression, ChainExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_ClassBody_ClassBody_ref(this: *mut Self, args: *const ClassBody) -> *mut ClassBody {
        let memory = Self::Allocate(this, size_of::<ClassBody>(), align_of::<ClassBody>());
        let object: *mut ClassBody = memory as *mut ClassBody;
        ClassBody::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ClassBody_ClassBody_ref_Lambda::to_fn(&Arena_New_ClassBody_ClassBody_ref_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ClassBody(this: *mut Self) -> *mut ClassBody {
        let memory = Self::Allocate(this, size_of::<ClassBody>(), align_of::<ClassBody>());
        let object: *mut ClassBody = rt::new_at(memory as *mut ClassBody, ClassBody::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ClassBody_Lambda::to_fn(&Arena_New_ClassBody_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ClassDeclaration_92c6(this: *mut Self, args: *const ClassDeclaration) -> *mut ClassDeclaration {
        let memory = Self::Allocate(this, size_of::<ClassDeclaration>(), align_of::<ClassDeclaration>());
        let object: *mut ClassDeclaration = rt::new_at(memory as *mut ClassDeclaration, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ClassDeclaration(this: *mut Self) -> *mut ClassDeclaration {
        let memory = Self::Allocate(this, size_of::<ClassDeclaration>(), align_of::<ClassDeclaration>());
        let object: *mut ClassDeclaration = rt::new_at(memory as *mut ClassDeclaration, ClassDeclaration::new());
        object
    }

    #[inline]
    pub unsafe fn New_ClassExpression_0c3b(this: *mut Self, args: *const ClassExpression) -> *mut ClassExpression {
        let memory = Self::Allocate(this, size_of::<ClassExpression>(), align_of::<ClassExpression>());
        let object: *mut ClassExpression = rt::new_at(memory as *mut ClassExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ClassExpression(this: *mut Self) -> *mut ClassExpression {
        let memory = Self::Allocate(this, size_of::<ClassExpression>(), align_of::<ClassExpression>());
        let object: *mut ClassExpression = rt::new_at(memory as *mut ClassExpression, ClassExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_bb91(this: *mut Self, args: *const ConditionalExpression) -> *mut ConditionalExpression {
        let memory = Self::Allocate(this, size_of::<ConditionalExpression>(), align_of::<ConditionalExpression>());
        let object: *mut ConditionalExpression = rt::new_at(memory as *mut ConditionalExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ConditionalExpression(this: *mut Self) -> *mut ConditionalExpression {
        let memory = Self::Allocate(this, size_of::<ConditionalExpression>(), align_of::<ConditionalExpression>());
        let object: *mut ConditionalExpression =
            rt::new_at(memory as *mut ConditionalExpression, ConditionalExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_3409(this: *mut Self, args: *const ContinueStatement) -> *mut ContinueStatement {
        let memory = Self::Allocate(this, size_of::<ContinueStatement>(), align_of::<ContinueStatement>());
        let object: *mut ContinueStatement = rt::new_at(memory as *mut ContinueStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ContinueStatement(this: *mut Self) -> *mut ContinueStatement {
        let memory = Self::Allocate(this, size_of::<ContinueStatement>(), align_of::<ContinueStatement>());
        let object: *mut ContinueStatement = rt::new_at(memory as *mut ContinueStatement, ContinueStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_8ccf(this: *mut Self, args: *const DebuggerStatement) -> *mut DebuggerStatement {
        let memory = Self::Allocate(this, size_of::<DebuggerStatement>(), align_of::<DebuggerStatement>());
        let object: *mut DebuggerStatement = rt::new_at(memory as *mut DebuggerStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_DebuggerStatement(this: *mut Self) -> *mut DebuggerStatement {
        let memory = Self::Allocate(this, size_of::<DebuggerStatement>(), align_of::<DebuggerStatement>());
        let object: *mut DebuggerStatement = rt::new_at(memory as *mut DebuggerStatement, DebuggerStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_DoWhileStatement_6571(this: *mut Self, args: *const DoWhileStatement) -> *mut DoWhileStatement {
        let memory = Self::Allocate(this, size_of::<DoWhileStatement>(), align_of::<DoWhileStatement>());
        let object: *mut DoWhileStatement = rt::new_at(memory as *mut DoWhileStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_DoWhileStatement(this: *mut Self) -> *mut DoWhileStatement {
        let memory = Self::Allocate(this, size_of::<DoWhileStatement>(), align_of::<DoWhileStatement>());
        let object: *mut DoWhileStatement = rt::new_at(memory as *mut DoWhileStatement, DoWhileStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_EmptyStatement_8850(this: *mut Self, args: *const EmptyStatement) -> *mut EmptyStatement {
        let memory = Self::Allocate(this, size_of::<EmptyStatement>(), align_of::<EmptyStatement>());
        let object: *mut EmptyStatement = rt::new_at(memory as *mut EmptyStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_EmptyStatement(this: *mut Self) -> *mut EmptyStatement {
        let memory = Self::Allocate(this, size_of::<EmptyStatement>(), align_of::<EmptyStatement>());
        let object: *mut EmptyStatement = rt::new_at(memory as *mut EmptyStatement, EmptyStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_6dad(this: *mut Self, args: *const ExpressionStatement) -> *mut ExpressionStatement {
        let memory = Self::Allocate(this, size_of::<ExpressionStatement>(), align_of::<ExpressionStatement>());
        let object: *mut ExpressionStatement = rt::new_at(memory as *mut ExpressionStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ExpressionStatement(this: *mut Self) -> *mut ExpressionStatement {
        let memory = Self::Allocate(this, size_of::<ExpressionStatement>(), align_of::<ExpressionStatement>());
        let object: *mut ExpressionStatement =
            rt::new_at(memory as *mut ExpressionStatement, ExpressionStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_ForInStatement_b613(this: *mut Self, args: *const ForInStatement) -> *mut ForInStatement {
        let memory = Self::Allocate(this, size_of::<ForInStatement>(), align_of::<ForInStatement>());
        let object: *mut ForInStatement = rt::new_at(memory as *mut ForInStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ForInStatement(this: *mut Self) -> *mut ForInStatement {
        let memory = Self::Allocate(this, size_of::<ForInStatement>(), align_of::<ForInStatement>());
        let object: *mut ForInStatement = rt::new_at(memory as *mut ForInStatement, ForInStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_ForOfStatement_7550(this: *mut Self, args: *const ForOfStatement) -> *mut ForOfStatement {
        let memory = Self::Allocate(this, size_of::<ForOfStatement>(), align_of::<ForOfStatement>());
        let object: *mut ForOfStatement = rt::new_at(memory as *mut ForOfStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ForOfStatement(this: *mut Self) -> *mut ForOfStatement {
        let memory = Self::Allocate(this, size_of::<ForOfStatement>(), align_of::<ForOfStatement>());
        let object: *mut ForOfStatement = rt::new_at(memory as *mut ForOfStatement, ForOfStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_ForStatement_ForStatement_ref(this: *mut Self, args: *const ForStatement) -> *mut ForStatement {
        let memory = Self::Allocate(this, size_of::<ForStatement>(), align_of::<ForStatement>());
        let object: *mut ForStatement = rt::new_at(memory as *mut ForStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ForStatement(this: *mut Self) -> *mut ForStatement {
        let memory = Self::Allocate(this, size_of::<ForStatement>(), align_of::<ForStatement>());
        let object: *mut ForStatement = rt::new_at(memory as *mut ForStatement, ForStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_5831(this: *mut Self, args: *const FunctionDeclaration) -> *mut FunctionDeclaration {
        let memory = Self::Allocate(this, size_of::<FunctionDeclaration>(), align_of::<FunctionDeclaration>());
        let object: *mut FunctionDeclaration = memory as *mut FunctionDeclaration;
        FunctionDeclaration::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_5831_Lambda::to_fn(&Arena_New_5831_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_FunctionDeclaration(this: *mut Self) -> *mut FunctionDeclaration {
        let memory = Self::Allocate(this, size_of::<FunctionDeclaration>(), align_of::<FunctionDeclaration>());
        let object: *mut FunctionDeclaration =
            rt::new_at(memory as *mut FunctionDeclaration, FunctionDeclaration::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_FunctionDeclaration_Lambda::to_fn(&Arena_New_FunctionDeclaration_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_5d2f(this: *mut Self, args: *const FunctionExpression) -> *mut FunctionExpression {
        let memory = Self::Allocate(this, size_of::<FunctionExpression>(), align_of::<FunctionExpression>());
        let object: *mut FunctionExpression = memory as *mut FunctionExpression;
        FunctionExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_5d2f_Lambda::to_fn(&Arena_New_5d2f_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_FunctionExpression(this: *mut Self) -> *mut FunctionExpression {
        let memory = Self::Allocate(this, size_of::<FunctionExpression>(), align_of::<FunctionExpression>());
        let object: *mut FunctionExpression = rt::new_at(memory as *mut FunctionExpression, FunctionExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_FunctionExpression_Lambda::to_fn(&Arena_New_FunctionExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_Identifier_Identifier_ref(this: *mut Self, args: *const Identifier) -> *mut Identifier {
        let memory = Self::Allocate(this, size_of::<Identifier>(), align_of::<Identifier>());
        let object: *mut Identifier = rt::new_at(memory as *mut Identifier, *args);
        object
    }

    #[inline]
    pub unsafe fn New_Identifier(this: *mut Self) -> *mut Identifier {
        let memory = Self::Allocate(this, size_of::<Identifier>(), align_of::<Identifier>());
        let object: *mut Identifier = rt::new_at(memory as *mut Identifier, Identifier::new());
        object
    }

    #[inline]
    pub unsafe fn New_IfStatement_IfStatement_ref(this: *mut Self, args: *const IfStatement) -> *mut IfStatement {
        let memory = Self::Allocate(this, size_of::<IfStatement>(), align_of::<IfStatement>());
        let object: *mut IfStatement = rt::new_at(memory as *mut IfStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_IfStatement(this: *mut Self) -> *mut IfStatement {
        let memory = Self::Allocate(this, size_of::<IfStatement>(), align_of::<IfStatement>());
        let object: *mut IfStatement = rt::new_at(memory as *mut IfStatement, IfStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_ImportExpression_3642(this: *mut Self, args: *const ImportExpression) -> *mut ImportExpression {
        let memory = Self::Allocate(this, size_of::<ImportExpression>(), align_of::<ImportExpression>());
        let object: *mut ImportExpression = rt::new_at(memory as *mut ImportExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ImportExpression(this: *mut Self) -> *mut ImportExpression {
        let memory = Self::Allocate(this, size_of::<ImportExpression>(), align_of::<ImportExpression>());
        let object: *mut ImportExpression = rt::new_at(memory as *mut ImportExpression, ImportExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_LabeledStatement_843e(this: *mut Self, args: *const LabeledStatement) -> *mut LabeledStatement {
        let memory = Self::Allocate(this, size_of::<LabeledStatement>(), align_of::<LabeledStatement>());
        let object: *mut LabeledStatement = rt::new_at(memory as *mut LabeledStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_LabeledStatement(this: *mut Self) -> *mut LabeledStatement {
        let memory = Self::Allocate(this, size_of::<LabeledStatement>(), align_of::<LabeledStatement>());
        let object: *mut LabeledStatement = rt::new_at(memory as *mut LabeledStatement, LabeledStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_1539(this: *mut Self, args: *const LogicalExpression) -> *mut LogicalExpression {
        let memory = Self::Allocate(this, size_of::<LogicalExpression>(), align_of::<LogicalExpression>());
        let object: *mut LogicalExpression = rt::new_at(memory as *mut LogicalExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_LogicalExpression(this: *mut Self) -> *mut LogicalExpression {
        let memory = Self::Allocate(this, size_of::<LogicalExpression>(), align_of::<LogicalExpression>());
        let object: *mut LogicalExpression = rt::new_at(memory as *mut LogicalExpression, LogicalExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_MemberExpression_a318(this: *mut Self, args: *const MemberExpression) -> *mut MemberExpression {
        let memory = Self::Allocate(this, size_of::<MemberExpression>(), align_of::<MemberExpression>());
        let object: *mut MemberExpression = rt::new_at(memory as *mut MemberExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_MemberExpression(this: *mut Self) -> *mut MemberExpression {
        let memory = Self::Allocate(this, size_of::<MemberExpression>(), align_of::<MemberExpression>());
        let object: *mut MemberExpression = rt::new_at(memory as *mut MemberExpression, MemberExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_MetaProperty_MetaProperty_ref(this: *mut Self, args: *const MetaProperty) -> *mut MetaProperty {
        let memory = Self::Allocate(this, size_of::<MetaProperty>(), align_of::<MetaProperty>());
        let object: *mut MetaProperty = rt::new_at(memory as *mut MetaProperty, *args);
        object
    }

    #[inline]
    pub unsafe fn New_MetaProperty(this: *mut Self) -> *mut MetaProperty {
        let memory = Self::Allocate(this, size_of::<MetaProperty>(), align_of::<MetaProperty>());
        let object: *mut MetaProperty = rt::new_at(memory as *mut MetaProperty, MetaProperty::new());
        object
    }

    #[inline]
    pub unsafe fn New_MethodDefinition_5ba1(this: *mut Self, args: *const MethodDefinition) -> *mut MethodDefinition {
        let memory = Self::Allocate(this, size_of::<MethodDefinition>(), align_of::<MethodDefinition>());
        let object: *mut MethodDefinition = rt::new_at(memory as *mut MethodDefinition, *args);
        object
    }

    #[inline]
    pub unsafe fn New_MethodDefinition(this: *mut Self) -> *mut MethodDefinition {
        let memory = Self::Allocate(this, size_of::<MethodDefinition>(), align_of::<MethodDefinition>());
        let object: *mut MethodDefinition = rt::new_at(memory as *mut MethodDefinition, MethodDefinition::new());
        object
    }

    #[inline]
    pub unsafe fn New_f36a(this: *mut Self, args: *const NativeCallExpression) -> *mut NativeCallExpression {
        let memory = Self::Allocate(this, size_of::<NativeCallExpression>(), align_of::<NativeCallExpression>());
        let object: *mut NativeCallExpression = memory as *mut NativeCallExpression;
        NativeCallExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_f36a_Lambda::to_fn(&Arena_New_f36a_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_NativeCallExpression(this: *mut Self) -> *mut NativeCallExpression {
        let memory = Self::Allocate(this, size_of::<NativeCallExpression>(), align_of::<NativeCallExpression>());
        let object: *mut NativeCallExpression =
            rt::new_at(memory as *mut NativeCallExpression, NativeCallExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_NativeCallExpression_Lambda::to_fn(&Arena_New_NativeCallExpression_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_NewExpression_NewExpression_ref(
        this: *mut Self,
        args: *const NewExpression,
    ) -> *mut NewExpression {
        let memory = Self::Allocate(this, size_of::<NewExpression>(), align_of::<NewExpression>());
        let object: *mut NewExpression = memory as *mut NewExpression;
        NewExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_NewExpression_NewExpression_ref_Lambda::to_fn(
                    &Arena_New_NewExpression_NewExpression_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_NewExpression(this: *mut Self) -> *mut NewExpression {
        let memory = Self::Allocate(this, size_of::<NewExpression>(), align_of::<NewExpression>());
        let object: *mut NewExpression = rt::new_at(memory as *mut NewExpression, NewExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_NewExpression_Lambda::to_fn(&Arena_New_NewExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_NullLiteral_NullLiteral_ref(this: *mut Self, args: *const NullLiteral) -> *mut NullLiteral {
        let memory = Self::Allocate(this, size_of::<NullLiteral>(), align_of::<NullLiteral>());
        let object: *mut NullLiteral = rt::new_at(memory as *mut NullLiteral, *args);
        object
    }

    #[inline]
    pub unsafe fn New_NullLiteral(this: *mut Self) -> *mut NullLiteral {
        let memory = Self::Allocate(this, size_of::<NullLiteral>(), align_of::<NullLiteral>());
        let object: *mut NullLiteral = rt::new_at(memory as *mut NullLiteral, NullLiteral::new());
        object
    }

    #[inline]
    pub unsafe fn New_NumericLiteral_940a(this: *mut Self, args: *const NumericLiteral) -> *mut NumericLiteral {
        let memory = Self::Allocate(this, size_of::<NumericLiteral>(), align_of::<NumericLiteral>());
        let object: *mut NumericLiteral = rt::new_at(memory as *mut NumericLiteral, *args);
        object
    }

    #[inline]
    pub unsafe fn New_NumericLiteral(this: *mut Self) -> *mut NumericLiteral {
        let memory = Self::Allocate(this, size_of::<NumericLiteral>(), align_of::<NumericLiteral>());
        let object: *mut NumericLiteral = rt::new_at(memory as *mut NumericLiteral, NumericLiteral::new());
        object
    }

    #[inline]
    pub unsafe fn New_ObjectExpression_d185(this: *mut Self, args: *const ObjectExpression) -> *mut ObjectExpression {
        let memory = Self::Allocate(this, size_of::<ObjectExpression>(), align_of::<ObjectExpression>());
        let object: *mut ObjectExpression = memory as *mut ObjectExpression;
        ObjectExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ObjectExpression_d185_Lambda::to_fn(&Arena_New_ObjectExpression_d185_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ObjectExpression(this: *mut Self) -> *mut ObjectExpression {
        let memory = Self::Allocate(this, size_of::<ObjectExpression>(), align_of::<ObjectExpression>());
        let object: *mut ObjectExpression = rt::new_at(memory as *mut ObjectExpression, ObjectExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ObjectExpression_Lambda::to_fn(&Arena_New_ObjectExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ObjectPattern_ObjectPattern_ref(
        this: *mut Self,
        args: *const ObjectPattern,
    ) -> *mut ObjectPattern {
        let memory = Self::Allocate(this, size_of::<ObjectPattern>(), align_of::<ObjectPattern>());
        let object: *mut ObjectPattern = memory as *mut ObjectPattern;
        ObjectPattern::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ObjectPattern_ObjectPattern_ref_Lambda::to_fn(
                    &Arena_New_ObjectPattern_ObjectPattern_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ObjectPattern(this: *mut Self) -> *mut ObjectPattern {
        let memory = Self::Allocate(this, size_of::<ObjectPattern>(), align_of::<ObjectPattern>());
        let object: *mut ObjectPattern = rt::new_at(memory as *mut ObjectPattern, ObjectPattern::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_ObjectPattern_Lambda::to_fn(&Arena_New_ObjectPattern_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_c31d(this: *mut Self, args: *const PrivateIdentifier) -> *mut PrivateIdentifier {
        let memory = Self::Allocate(this, size_of::<PrivateIdentifier>(), align_of::<PrivateIdentifier>());
        let object: *mut PrivateIdentifier = rt::new_at(memory as *mut PrivateIdentifier, *args);
        object
    }

    #[inline]
    pub unsafe fn New_PrivateIdentifier(this: *mut Self) -> *mut PrivateIdentifier {
        let memory = Self::Allocate(this, size_of::<PrivateIdentifier>(), align_of::<PrivateIdentifier>());
        let object: *mut PrivateIdentifier = rt::new_at(memory as *mut PrivateIdentifier, PrivateIdentifier::new());
        object
    }

    #[inline]
    pub unsafe fn New_Program_Program_ref(this: *mut Self, args: *const Program) -> *mut Program {
        let memory = Self::Allocate(this, size_of::<Program>(), align_of::<Program>());
        let object: *mut Program = memory as *mut Program;
        Program::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_Program_Program_ref_Lambda::to_fn(&Arena_New_Program_Program_ref_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_Program(this: *mut Self) -> *mut Program {
        let memory = Self::Allocate(this, size_of::<Program>(), align_of::<Program>());
        let object: *mut Program = rt::new_at(memory as *mut Program, Program::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_Program_Lambda::to_fn(&Arena_New_Program_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_Property_Property_ref(this: *mut Self, args: *const Property) -> *mut Property {
        let memory = Self::Allocate(this, size_of::<Property>(), align_of::<Property>());
        let object: *mut Property = rt::new_at(memory as *mut Property, *args);
        object
    }

    #[inline]
    pub unsafe fn New_Property(this: *mut Self) -> *mut Property {
        let memory = Self::Allocate(this, size_of::<Property>(), align_of::<Property>());
        let object: *mut Property = rt::new_at(memory as *mut Property, Property::new());
        object
    }

    #[inline]
    pub unsafe fn New_1bfa(this: *mut Self, args: *const PropertyDefinition) -> *mut PropertyDefinition {
        let memory = Self::Allocate(this, size_of::<PropertyDefinition>(), align_of::<PropertyDefinition>());
        let object: *mut PropertyDefinition = rt::new_at(memory as *mut PropertyDefinition, *args);
        object
    }

    #[inline]
    pub unsafe fn New_PropertyDefinition(this: *mut Self) -> *mut PropertyDefinition {
        let memory = Self::Allocate(this, size_of::<PropertyDefinition>(), align_of::<PropertyDefinition>());
        let object: *mut PropertyDefinition = rt::new_at(memory as *mut PropertyDefinition, PropertyDefinition::new());
        object
    }

    #[inline]
    pub unsafe fn New_RegExpLiteral_RegExpLiteral_ref(
        this: *mut Self,
        args: *const RegExpLiteral,
    ) -> *mut RegExpLiteral {
        let memory = Self::Allocate(this, size_of::<RegExpLiteral>(), align_of::<RegExpLiteral>());
        let object: *mut RegExpLiteral = rt::new_at(memory as *mut RegExpLiteral, *args);
        object
    }

    #[inline]
    pub unsafe fn New_RegExpLiteral(this: *mut Self) -> *mut RegExpLiteral {
        let memory = Self::Allocate(this, size_of::<RegExpLiteral>(), align_of::<RegExpLiteral>());
        let object: *mut RegExpLiteral = rt::new_at(memory as *mut RegExpLiteral, RegExpLiteral::new());
        object
    }

    #[inline]
    pub unsafe fn New_RestElement_RestElement_ref(this: *mut Self, args: *const RestElement) -> *mut RestElement {
        let memory = Self::Allocate(this, size_of::<RestElement>(), align_of::<RestElement>());
        let object: *mut RestElement = rt::new_at(memory as *mut RestElement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_RestElement(this: *mut Self) -> *mut RestElement {
        let memory = Self::Allocate(this, size_of::<RestElement>(), align_of::<RestElement>());
        let object: *mut RestElement = rt::new_at(memory as *mut RestElement, RestElement::new());
        object
    }

    #[inline]
    pub unsafe fn New_ReturnStatement_56fc(this: *mut Self, args: *const ReturnStatement) -> *mut ReturnStatement {
        let memory = Self::Allocate(this, size_of::<ReturnStatement>(), align_of::<ReturnStatement>());
        let object: *mut ReturnStatement = rt::new_at(memory as *mut ReturnStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ReturnStatement(this: *mut Self) -> *mut ReturnStatement {
        let memory = Self::Allocate(this, size_of::<ReturnStatement>(), align_of::<ReturnStatement>());
        let object: *mut ReturnStatement = rt::new_at(memory as *mut ReturnStatement, ReturnStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_c9bb(this: *mut Self, args: *const SequenceExpression) -> *mut SequenceExpression {
        let memory = Self::Allocate(this, size_of::<SequenceExpression>(), align_of::<SequenceExpression>());
        let object: *mut SequenceExpression = memory as *mut SequenceExpression;
        SequenceExpression::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_c9bb_Lambda::to_fn(&Arena_New_c9bb_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_SequenceExpression(this: *mut Self) -> *mut SequenceExpression {
        let memory = Self::Allocate(this, size_of::<SequenceExpression>(), align_of::<SequenceExpression>());
        let object: *mut SequenceExpression = rt::new_at(memory as *mut SequenceExpression, SequenceExpression::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_SequenceExpression_Lambda::to_fn(&Arena_New_SequenceExpression_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_SpreadElement_SpreadElement_ref(
        this: *mut Self,
        args: *const SpreadElement,
    ) -> *mut SpreadElement {
        let memory = Self::Allocate(this, size_of::<SpreadElement>(), align_of::<SpreadElement>());
        let object: *mut SpreadElement = rt::new_at(memory as *mut SpreadElement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_SpreadElement(this: *mut Self) -> *mut SpreadElement {
        let memory = Self::Allocate(this, size_of::<SpreadElement>(), align_of::<SpreadElement>());
        let object: *mut SpreadElement = rt::new_at(memory as *mut SpreadElement, SpreadElement::new());
        object
    }

    #[inline]
    pub unsafe fn New_StaticBlock_StaticBlock_ref(this: *mut Self, args: *const StaticBlock) -> *mut StaticBlock {
        let memory = Self::Allocate(this, size_of::<StaticBlock>(), align_of::<StaticBlock>());
        let object: *mut StaticBlock = memory as *mut StaticBlock;
        StaticBlock::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_StaticBlock_StaticBlock_ref_Lambda::to_fn(
                    &Arena_New_StaticBlock_StaticBlock_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_StaticBlock(this: *mut Self) -> *mut StaticBlock {
        let memory = Self::Allocate(this, size_of::<StaticBlock>(), align_of::<StaticBlock>());
        let object: *mut StaticBlock = rt::new_at(memory as *mut StaticBlock, StaticBlock::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_StaticBlock_Lambda::to_fn(&Arena_New_StaticBlock_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_StringLiteral_StringLiteral_ref(
        this: *mut Self,
        args: *const StringLiteral,
    ) -> *mut StringLiteral {
        let memory = Self::Allocate(this, size_of::<StringLiteral>(), align_of::<StringLiteral>());
        let object: *mut StringLiteral = memory as *mut StringLiteral;
        StringLiteral::ctor_StringLiteral_ref(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_StringLiteral_StringLiteral_ref_Lambda::to_fn(
                    &Arena_New_StringLiteral_StringLiteral_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_StringLiteral(this: *mut Self) -> *mut StringLiteral {
        let memory = Self::Allocate(this, size_of::<StringLiteral>(), align_of::<StringLiteral>());
        let object: *mut StringLiteral = memory as *mut StringLiteral;
        StringLiteral::ctor(object);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_StringLiteral_Lambda::to_fn(&Arena_New_StringLiteral_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_Super_Super_ref(this: *mut Self, args: *const Super) -> *mut Super {
        let memory = Self::Allocate(this, size_of::<Super>(), align_of::<Super>());
        let object: *mut Super = rt::new_at(memory as *mut Super, *args);
        object
    }

    #[inline]
    pub unsafe fn New_Super(this: *mut Self) -> *mut Super {
        let memory = Self::Allocate(this, size_of::<Super>(), align_of::<Super>());
        let object: *mut Super = rt::new_at(memory as *mut Super, Super::new());
        object
    }

    #[inline]
    pub unsafe fn New_SwitchCase_SwitchCase_ref(this: *mut Self, args: *const SwitchCase) -> *mut SwitchCase {
        let memory = Self::Allocate(this, size_of::<SwitchCase>(), align_of::<SwitchCase>());
        let object: *mut SwitchCase = memory as *mut SwitchCase;
        SwitchCase::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_SwitchCase_SwitchCase_ref_Lambda::to_fn(
                    &Arena_New_SwitchCase_SwitchCase_ref_Lambda { _empty: 0 },
                ),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_SwitchCase(this: *mut Self) -> *mut SwitchCase {
        let memory = Self::Allocate(this, size_of::<SwitchCase>(), align_of::<SwitchCase>());
        let object: *mut SwitchCase = rt::new_at(memory as *mut SwitchCase, SwitchCase::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_SwitchCase_Lambda::to_fn(&Arena_New_SwitchCase_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_SwitchStatement_5529(this: *mut Self, args: *const SwitchStatement) -> *mut SwitchStatement {
        let memory = Self::Allocate(this, size_of::<SwitchStatement>(), align_of::<SwitchStatement>());
        let object: *mut SwitchStatement = memory as *mut SwitchStatement;
        SwitchStatement::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_SwitchStatement_5529_Lambda::to_fn(&Arena_New_SwitchStatement_5529_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_SwitchStatement(this: *mut Self) -> *mut SwitchStatement {
        let memory = Self::Allocate(this, size_of::<SwitchStatement>(), align_of::<SwitchStatement>());
        let object: *mut SwitchStatement = rt::new_at(memory as *mut SwitchStatement, SwitchStatement::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_SwitchStatement_Lambda::to_fn(&Arena_New_SwitchStatement_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_7337(this: *mut Self, args: *const TaggedTemplateExpression) -> *mut TaggedTemplateExpression {
        let memory =
            Self::Allocate(this, size_of::<TaggedTemplateExpression>(), align_of::<TaggedTemplateExpression>());
        let object: *mut TaggedTemplateExpression = rt::new_at(memory as *mut TaggedTemplateExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_TaggedTemplateExpression(this: *mut Self) -> *mut TaggedTemplateExpression {
        let memory =
            Self::Allocate(this, size_of::<TaggedTemplateExpression>(), align_of::<TaggedTemplateExpression>());
        let object: *mut TaggedTemplateExpression =
            rt::new_at(memory as *mut TaggedTemplateExpression, TaggedTemplateExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_TemplateElement_e0b4(this: *mut Self, args: *const TemplateElement) -> *mut TemplateElement {
        let memory = Self::Allocate(this, size_of::<TemplateElement>(), align_of::<TemplateElement>());
        let object: *mut TemplateElement = memory as *mut TemplateElement;
        TemplateElement::ctor_TemplateElement_ref(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_TemplateElement_e0b4_Lambda::to_fn(&Arena_New_TemplateElement_e0b4_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_TemplateElement(this: *mut Self) -> *mut TemplateElement {
        let memory = Self::Allocate(this, size_of::<TemplateElement>(), align_of::<TemplateElement>());
        let object: *mut TemplateElement = memory as *mut TemplateElement;
        TemplateElement::ctor(object);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_TemplateElement_Lambda::to_fn(&Arena_New_TemplateElement_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_TemplateLiteral_2785(this: *mut Self, args: *const TemplateLiteral) -> *mut TemplateLiteral {
        let memory = Self::Allocate(this, size_of::<TemplateLiteral>(), align_of::<TemplateLiteral>());
        let object: *mut TemplateLiteral = memory as *mut TemplateLiteral;
        TemplateLiteral::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_TemplateLiteral_2785_Lambda::to_fn(&Arena_New_TemplateLiteral_2785_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_TemplateLiteral(this: *mut Self) -> *mut TemplateLiteral {
        let memory = Self::Allocate(this, size_of::<TemplateLiteral>(), align_of::<TemplateLiteral>());
        let object: *mut TemplateLiteral = rt::new_at(memory as *mut TemplateLiteral, TemplateLiteral::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_TemplateLiteral_Lambda::to_fn(&Arena_New_TemplateLiteral_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_ThisExpression_1c54(this: *mut Self, args: *const ThisExpression) -> *mut ThisExpression {
        let memory = Self::Allocate(this, size_of::<ThisExpression>(), align_of::<ThisExpression>());
        let object: *mut ThisExpression = rt::new_at(memory as *mut ThisExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ThisExpression(this: *mut Self) -> *mut ThisExpression {
        let memory = Self::Allocate(this, size_of::<ThisExpression>(), align_of::<ThisExpression>());
        let object: *mut ThisExpression = rt::new_at(memory as *mut ThisExpression, ThisExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_ThrowStatement_e445(this: *mut Self, args: *const ThrowStatement) -> *mut ThrowStatement {
        let memory = Self::Allocate(this, size_of::<ThrowStatement>(), align_of::<ThrowStatement>());
        let object: *mut ThrowStatement = rt::new_at(memory as *mut ThrowStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_ThrowStatement(this: *mut Self) -> *mut ThrowStatement {
        let memory = Self::Allocate(this, size_of::<ThrowStatement>(), align_of::<ThrowStatement>());
        let object: *mut ThrowStatement = rt::new_at(memory as *mut ThrowStatement, ThrowStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_TryStatement_TryStatement_ref(this: *mut Self, args: *const TryStatement) -> *mut TryStatement {
        let memory = Self::Allocate(this, size_of::<TryStatement>(), align_of::<TryStatement>());
        let object: *mut TryStatement = rt::new_at(memory as *mut TryStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_TryStatement(this: *mut Self) -> *mut TryStatement {
        let memory = Self::Allocate(this, size_of::<TryStatement>(), align_of::<TryStatement>());
        let object: *mut TryStatement = rt::new_at(memory as *mut TryStatement, TryStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_UnaryExpression_626b(this: *mut Self, args: *const UnaryExpression) -> *mut UnaryExpression {
        let memory = Self::Allocate(this, size_of::<UnaryExpression>(), align_of::<UnaryExpression>());
        let object: *mut UnaryExpression = rt::new_at(memory as *mut UnaryExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_UnaryExpression(this: *mut Self) -> *mut UnaryExpression {
        let memory = Self::Allocate(this, size_of::<UnaryExpression>(), align_of::<UnaryExpression>());
        let object: *mut UnaryExpression = rt::new_at(memory as *mut UnaryExpression, UnaryExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_UpdateExpression_5a96(this: *mut Self, args: *const UpdateExpression) -> *mut UpdateExpression {
        let memory = Self::Allocate(this, size_of::<UpdateExpression>(), align_of::<UpdateExpression>());
        let object: *mut UpdateExpression = rt::new_at(memory as *mut UpdateExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_UpdateExpression(this: *mut Self) -> *mut UpdateExpression {
        let memory = Self::Allocate(this, size_of::<UpdateExpression>(), align_of::<UpdateExpression>());
        let object: *mut UpdateExpression = rt::new_at(memory as *mut UpdateExpression, UpdateExpression::new());
        object
    }

    #[inline]
    pub unsafe fn New_d09e(this: *mut Self, args: *const VariableDeclaration) -> *mut VariableDeclaration {
        let memory = Self::Allocate(this, size_of::<VariableDeclaration>(), align_of::<VariableDeclaration>());
        let object: *mut VariableDeclaration = memory as *mut VariableDeclaration;
        VariableDeclaration::ctor(object, args);
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_d09e_Lambda::to_fn(&Arena_New_d09e_Lambda { _empty: 0 }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_VariableDeclaration(this: *mut Self) -> *mut VariableDeclaration {
        let memory = Self::Allocate(this, size_of::<VariableDeclaration>(), align_of::<VariableDeclaration>());
        let object: *mut VariableDeclaration =
            rt::new_at(memory as *mut VariableDeclaration, VariableDeclaration::new());
        vector_Destructor::push_back(
            &raw mut (*this).destructors_,
            &mut Arena_Destructor {
                object: object as *mut rt::c_void,
                destroy: Arena_New_VariableDeclaration_Lambda::to_fn(&Arena_New_VariableDeclaration_Lambda {
                    _empty: 0,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn New_f4e1(this: *mut Self, args: *const VariableDeclarator) -> *mut VariableDeclarator {
        let memory = Self::Allocate(this, size_of::<VariableDeclarator>(), align_of::<VariableDeclarator>());
        let object: *mut VariableDeclarator = rt::new_at(memory as *mut VariableDeclarator, *args);
        object
    }

    #[inline]
    pub unsafe fn New_VariableDeclarator(this: *mut Self) -> *mut VariableDeclarator {
        let memory = Self::Allocate(this, size_of::<VariableDeclarator>(), align_of::<VariableDeclarator>());
        let object: *mut VariableDeclarator = rt::new_at(memory as *mut VariableDeclarator, VariableDeclarator::new());
        object
    }

    #[inline]
    pub unsafe fn New_WhileStatement_430c(this: *mut Self, args: *const WhileStatement) -> *mut WhileStatement {
        let memory = Self::Allocate(this, size_of::<WhileStatement>(), align_of::<WhileStatement>());
        let object: *mut WhileStatement = rt::new_at(memory as *mut WhileStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_WhileStatement(this: *mut Self) -> *mut WhileStatement {
        let memory = Self::Allocate(this, size_of::<WhileStatement>(), align_of::<WhileStatement>());
        let object: *mut WhileStatement = rt::new_at(memory as *mut WhileStatement, WhileStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_WithStatement_WithStatement_ref(
        this: *mut Self,
        args: *const WithStatement,
    ) -> *mut WithStatement {
        let memory = Self::Allocate(this, size_of::<WithStatement>(), align_of::<WithStatement>());
        let object: *mut WithStatement = rt::new_at(memory as *mut WithStatement, *args);
        object
    }

    #[inline]
    pub unsafe fn New_WithStatement(this: *mut Self) -> *mut WithStatement {
        let memory = Self::Allocate(this, size_of::<WithStatement>(), align_of::<WithStatement>());
        let object: *mut WithStatement = rt::new_at(memory as *mut WithStatement, WithStatement::new());
        object
    }

    #[inline]
    pub unsafe fn New_YieldExpression_c41a(this: *mut Self, args: *const YieldExpression) -> *mut YieldExpression {
        let memory = Self::Allocate(this, size_of::<YieldExpression>(), align_of::<YieldExpression>());
        let object: *mut YieldExpression = rt::new_at(memory as *mut YieldExpression, *args);
        object
    }

    #[inline]
    pub unsafe fn New_YieldExpression(this: *mut Self) -> *mut YieldExpression {
        let memory = Self::Allocate(this, size_of::<YieldExpression>(), align_of::<YieldExpression>());
        let object: *mut YieldExpression = rt::new_at(memory as *mut YieldExpression, YieldExpression::new());
        object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_SwitchCase_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_SwitchStatement_5529_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ObjectExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_f36a_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_NewExpression_NewExpression_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ObjectExpression_d185_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ArrayPattern_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_VariableDeclaration_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ArrayExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ArrowFunctionExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_BlockStatement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_d09e_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_TemplateLiteral_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_TemplateLiteral_2785_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ObjectPattern_ObjectPattern_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ClassBody_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_StringLiteral_StringLiteral_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_CallExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_Program_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_NewExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_c9bb_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_NativeCallExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_SwitchCase_SwitchCase_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_SwitchStatement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_Program_Program_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_BlockStatement_1de5_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_TemplateElement_e0b4_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_StaticBlock_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_TemplateElement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_b6d2_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_FunctionExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_FunctionDeclaration_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_5831_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_5d2f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_SequenceExpression_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ObjectPattern_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_StringLiteral_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ArrayExpression_405f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ArrayPattern_ArrayPattern_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_ClassBody_ClassBody_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_StaticBlock_StaticBlock_ref_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_New_CallExpression_ff1c_Lambda {
    pub _empty: u8,
}

impl Arena_New_Program_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ObjectExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_TemplateLiteral_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_SequenceExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_TemplateElement_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ArrayPattern_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_BlockStatement_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ObjectPattern_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_SwitchStatement_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_FunctionExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ArrayExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_FunctionDeclaration_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_VariableDeclaration_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_StringLiteral_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_SwitchCase_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_StaticBlock_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ClassBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_ArrowFunctionExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_NewExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_NativeCallExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_CallExpression_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }
}

impl Arena_New_SwitchCase_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ObjectExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ArrayPattern_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_VariableDeclaration_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ArrayExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ArrowFunctionExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_BlockStatement_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_TemplateLiteral_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ClassBody_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_CallExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_Program_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_NewExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_NativeCallExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_SwitchStatement_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_StaticBlock_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_TemplateElement_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_FunctionExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_FunctionDeclaration_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_SequenceExpression_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_ObjectPattern_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_StringLiteral_Lambda {
    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena_New_SwitchCase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { SwitchCase::dtor(p as *mut SwitchCase); }
}

impl Arena_New_ObjectExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ObjectExpression::dtor(p as *mut ObjectExpression); }
}

impl Arena_New_ArrayPattern_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ArrayPattern::dtor(p as *mut ArrayPattern); }
}

impl Arena_New_VariableDeclaration_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        VariableDeclaration::dtor(p as *mut VariableDeclaration);
    }
}

impl Arena_New_ArrayExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ArrayExpression::dtor(p as *mut ArrayExpression); }
}

impl Arena_New_ArrowFunctionExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        ArrowFunctionExpression::dtor(p as *mut ArrowFunctionExpression);
    }
}

impl Arena_New_BlockStatement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { BlockStatement::dtor(p as *mut BlockStatement); }
}

impl Arena_New_TemplateLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { TemplateLiteral::dtor(p as *mut TemplateLiteral); }
}

impl Arena_New_ClassBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ClassBody::dtor(p as *mut ClassBody); }
}

impl Arena_New_CallExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { CallExpression::dtor(p as *mut CallExpression); }
}

impl Arena_New_Program_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { Program::dtor(p as *mut Program); }
}

impl Arena_New_NewExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { NewExpression::dtor(p as *mut NewExpression); }
}

impl Arena_New_NativeCallExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        NativeCallExpression::dtor(p as *mut NativeCallExpression);
    }
}

impl Arena_New_SwitchStatement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { SwitchStatement::dtor(p as *mut SwitchStatement); }
}

impl Arena_New_StaticBlock_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { StaticBlock::dtor(p as *mut StaticBlock); }
}

impl Arena_New_TemplateElement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { TemplateElement::dtor(p as *mut TemplateElement); }
}

impl Arena_New_FunctionExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        FunctionExpression::dtor(p as *mut FunctionExpression);
    }
}

impl Arena_New_FunctionDeclaration_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        FunctionDeclaration::dtor(p as *mut FunctionDeclaration);
    }
}

impl Arena_New_SequenceExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        SequenceExpression::dtor(p as *mut SequenceExpression);
    }
}

impl Arena_New_ObjectPattern_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ObjectPattern::dtor(p as *mut ObjectPattern); }
}

impl Arena_New_StringLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { StringLiteral::dtor(p as *mut StringLiteral); }
}

impl Arena_New_ArrayExpression_405f_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ArrayExpression::dtor(p as *mut ArrayExpression); }
}

impl Arena_New_ArrayPattern_ArrayPattern_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ArrayPattern::dtor(p as *mut ArrayPattern); }
}

impl Arena_New_b6d2_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        ArrowFunctionExpression::dtor(p as *mut ArrowFunctionExpression);
    }
}

impl Arena_New_BlockStatement_1de5_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { BlockStatement::dtor(p as *mut BlockStatement); }
}

impl Arena_New_CallExpression_ff1c_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { CallExpression::dtor(p as *mut CallExpression); }
}

impl Arena_New_ClassBody_ClassBody_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ClassBody::dtor(p as *mut ClassBody); }
}

impl Arena_New_5831_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        FunctionDeclaration::dtor(p as *mut FunctionDeclaration);
    }
}

impl Arena_New_5d2f_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        FunctionExpression::dtor(p as *mut FunctionExpression);
    }
}

impl Arena_New_f36a_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        NativeCallExpression::dtor(p as *mut NativeCallExpression);
    }
}

impl Arena_New_NewExpression_NewExpression_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { NewExpression::dtor(p as *mut NewExpression); }
}

impl Arena_New_ObjectExpression_d185_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ObjectExpression::dtor(p as *mut ObjectExpression); }
}

impl Arena_New_ObjectPattern_ObjectPattern_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { ObjectPattern::dtor(p as *mut ObjectPattern); }
}

impl Arena_New_Program_Program_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { Program::dtor(p as *mut Program); }
}

impl Arena_New_c9bb_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        SequenceExpression::dtor(p as *mut SequenceExpression);
    }
}

impl Arena_New_StaticBlock_StaticBlock_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { StaticBlock::dtor(p as *mut StaticBlock); }
}

impl Arena_New_StringLiteral_StringLiteral_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { StringLiteral::dtor(p as *mut StringLiteral); }
}

impl Arena_New_SwitchCase_SwitchCase_ref_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { SwitchCase::dtor(p as *mut SwitchCase); }
}

impl Arena_New_SwitchStatement_5529_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { SwitchStatement::dtor(p as *mut SwitchStatement); }
}

impl Arena_New_TemplateElement_e0b4_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { TemplateElement::dtor(p as *mut TemplateElement); }
}

impl Arena_New_TemplateLiteral_2785_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) { TemplateLiteral::dtor(p as *mut TemplateLiteral); }
}

impl Arena_New_d09e_Lambda {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void) {
        VariableDeclaration::dtor(p as *mut VariableDeclaration);
    }
}

impl Arena {
    // Size of a pooled segment; requests larger than this get a segment of
    // their own that is not pooled.
    pub const kSegmentSize: usize = 64 * 1024;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_Destructor {
    pub object: *mut rt::c_void,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena_Segment {
    pub memory: *mut i8,
    pub size: usize,
}
