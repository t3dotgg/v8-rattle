// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/arena.cc, experimental/redline/fast/arena.h

use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, BlockStatement, CallExpression, ClassBody, Construct,
    ConstructCopy, Destroy, FunctionDeclaration, FunctionExpression, NativeCallExpression, New, NewExpression, New_2,
    ObjectExpression, ObjectPattern, Program, SequenceExpression, StaticBlock, StringLiteral, SwitchCase,
    SwitchStatement, TemplateElement, TemplateLiteral, VariableDeclaration,
};
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorArenaDestructor, VectorArenaSegment, VectorI8PtrAllocator};
use crate::lib::x86_64_linux_gnu::bits::string_fortified::memcpy;

/// A bump allocator owning every node of one program. Objects allocated here
/// live as long as the arena; objects with non-trivial destructors are
/// destroyed when the arena dies (in reverse allocation order). Mutators are
/// therefore free to detach subtrees and forget about them.
///
/// Memory comes in fixed-size segments that are recycled through a per-thread
/// pool (see arena.cc): a fuzzing worker creates and drops thousands of trees
/// per second, and with the pool a tree costs bump allocation only, no trips
/// to malloc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Arena {
    pub segments: VectorArenaSegment,
    pub destructors: VectorArenaDestructor,
    pub cursor: *mut i8,
    pub limit: *mut i8,
    pub bytes_allocated: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaDestructor {
    pub object: *mut rt::c_void,
    pub destroy: Option<unsafe fn(*mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaSegment {
    pub memory: *mut i8,
    pub size: usize,
}

impl Arena {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            segments: VectorArenaSegment::new(),
            destructors: VectorArenaDestructor::new(),
            cursor: std::ptr::null_mut::<i8>(),
            limit: std::ptr::null_mut::<i8>(),
            bytes_allocated: 0,
        }
    }

    #[inline]
    pub unsafe fn make_5<T: Copy>(this: *mut Self, args: *const T) -> *mut T
    where
        T: ConstructCopy,
        ArenaMakeClosure_2<T>: ToFn_2,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = memory as *mut T;
        <T as ConstructCopy>::construct_copy(object, args);
        VectorArenaDestructor::push_back_move_move(
            &raw mut (*this).destructors,
            ArenaDestructor {
                object: object as *mut rt::c_void,
                destroy: <ArenaMakeClosure_2<T> as ToFn_2>::to_fn(&ArenaMakeClosure_2::<T> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self) -> *mut T
    where
        T: New_2,
        ArenaMakeClosure<T>: ToFn,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New_2>::new());
        VectorArenaDestructor::push_back_move_move(
            &raw mut (*this).destructors,
            ArenaDestructor {
                object: object as *mut rt::c_void,
                destroy: <ArenaMakeClosure<T> as ToFn>::to_fn(&ArenaMakeClosure::<T> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                }),
            },
        );
        object
    }

    #[inline]
    pub unsafe fn make<T: Copy>(this: *mut Self, args: *const T) -> *mut T {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, *args);
        object
    }

    #[inline]
    pub unsafe fn make_3<T: Copy>(this: *mut Self) -> *mut T
    where
        T: New,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = rt::new_at(memory as *mut T, <T as New>::new());
        object
    }

    #[inline]
    pub unsafe fn make_4<T: Copy>(this: *mut Self) -> *mut T
    where
        T: Construct,
        ArenaMakeClosure<T>: ToFn_3,
    {
        let memory = Self::allocate(this, size_of::<T>(), align_of::<T>());
        let object = memory as *mut T;
        <T as Construct>::construct(object);
        VectorArenaDestructor::push_back_move_move(
            &raw mut (*this).destructors,
            ArenaDestructor {
                object: object as *mut rt::c_void,
                destroy: <ArenaMakeClosure<T> as ToFn_3>::to_fn(&ArenaMakeClosure::<T> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                }),
            },
        );
        object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaMakeClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArenaMakeClosure_2<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArenaMakeClosure<Program> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ObjectExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<TemplateLiteral> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<SequenceExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<TemplateElement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ArrayPattern> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<BlockStatement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ObjectPattern> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<SwitchStatement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<FunctionExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ArrayExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<FunctionDeclaration> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<VariableDeclaration> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<StringLiteral> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<SwitchCase> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<StaticBlock> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ClassBody> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<ArrowFunctionExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<NewExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<NativeCallExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure<CallExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl<T: Copy> ArenaMakeClosure<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(p as *mut T);
    }
}

impl ArenaMakeClosure_2<ArrayExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl<T: Copy> ArenaMakeClosure_2<T> {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *mut rt::c_void)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(p as *mut T);
    }
}

impl ArenaMakeClosure_2<ArrayPattern> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<ArrowFunctionExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<BlockStatement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<CallExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<ClassBody> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<FunctionDeclaration> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<FunctionExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<NativeCallExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<NewExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<ObjectExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<ObjectPattern> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<Program> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<SequenceExpression> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<StaticBlock> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<StringLiteral> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<SwitchCase> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<SwitchStatement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<TemplateElement> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<TemplateLiteral> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl ArenaMakeClosure_2<VariableDeclaration> {
    #[inline]
    pub unsafe fn __invoke(p: *mut rt::c_void) { Self::call(std::ptr::null::<Self>(), p); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> { Some(Self::__invoke) }
}

impl Arena {
    /// Size of a pooled segment; requests larger than this get a segment of
    /// their own that is not pooled.
    pub const SEGMENT_SIZE: usize = 64 * 1024;
}

pub trait ToFn: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)>;
}

pub trait ToFn_3: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)>;
}

pub trait ToFn_2: Sized {
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)>;
}

impl ToFn for ArenaMakeClosure<SwitchCase> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<SwitchCase>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ObjectExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ObjectExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ArrayPattern> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ArrayPattern>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<VariableDeclaration> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<VariableDeclaration>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ArrayExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ArrayExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ArrowFunctionExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ArrowFunctionExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<BlockStatement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<BlockStatement>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<TemplateLiteral> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<TemplateLiteral>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ClassBody> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ClassBody>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<CallExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<CallExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<Program> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<Program>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<NewExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<NewExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<NativeCallExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<NativeCallExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<SwitchStatement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<SwitchStatement>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<StaticBlock> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<StaticBlock>::to_fn(this)
    }
}

impl ToFn_3 for ArenaMakeClosure<TemplateElement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<TemplateElement>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<FunctionExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<FunctionExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<FunctionDeclaration> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<FunctionDeclaration>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<SequenceExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<SequenceExpression>::to_fn(this)
    }
}

impl ToFn for ArenaMakeClosure<ObjectPattern> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<ObjectPattern>::to_fn(this)
    }
}

impl ToFn_3 for ArenaMakeClosure<StringLiteral> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure::<StringLiteral>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ArrayExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ArrayExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ArrayPattern> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ArrayPattern>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ArrowFunctionExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ArrowFunctionExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<BlockStatement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<BlockStatement>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<CallExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<CallExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ClassBody> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ClassBody>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<FunctionDeclaration> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<FunctionDeclaration>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<FunctionExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<FunctionExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<NativeCallExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<NativeCallExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<NewExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<NewExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ObjectExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ObjectExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<ObjectPattern> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<ObjectPattern>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<Program> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<Program>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<SequenceExpression> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<SequenceExpression>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<StaticBlock> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<StaticBlock>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<StringLiteral> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<StringLiteral>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<SwitchCase> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<SwitchCase>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<SwitchStatement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<SwitchStatement>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<TemplateElement> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<TemplateElement>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<TemplateLiteral> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<TemplateLiteral>::to_fn(this)
    }
}

impl ToFn_2 for ArenaMakeClosure_2<VariableDeclaration> {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void)> {
        ArenaMakeClosure_2::<VariableDeclaration>::to_fn(this)
    }
}

/// Segments of SEGMENT_SIZE released by dead arenas, kept for reuse by the
/// thread that freed them. Bounded so that a thread which only frees (e.g. the
/// coordinator evicting corpus programs) cannot hoard memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentPool {
    pub free: VectorI8PtrAllocator,
}

impl SegmentPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { free: VectorI8PtrAllocator::new() } }

    /// 4 MB per thread
    pub const MAX_SEGMENTS: usize = 64;

    #[inline]
    pub unsafe fn take(this: *mut Self) -> *mut i8 {
        if VectorI8PtrAllocator::empty(&raw const (*this).free) {
            return rt::operator_new(size_of::<[i8; 65536]>()) as *mut i8;
        }
        let segment = *VectorI8PtrAllocator::back(&raw mut (*this).free);
        VectorI8PtrAllocator::pop_back(&raw mut (*this).free);
        segment
    }

    #[inline]
    pub unsafe fn give(this: *mut Self, segment: *mut i8) {
        if VectorI8PtrAllocator::size(&raw const (*this).free) >= Self::MAX_SEGMENTS {
            if !segment.is_null() {
                rt::operator_delete(segment as *mut rt::c_void);
            }
            return;
        }
        VectorI8PtrAllocator::push_back(&raw mut (*this).free, segment);
    }
}

pub unsafe fn thread_pool() -> *mut SegmentPool {
    // Deliberately leaked: an arena with static storage duration may be
    // destroyed after the thread's thread_local objects, and must still find
    // a live pool. Threads are long-lived in redline, so nothing accumulates.
    if !*THREAD_POOL_POOL_GUARD.p() {
        *THREAD_POOL_POOL.p() =
            rt::new_at(rt::operator_new(size_of::<SegmentPool>()) as *mut SegmentPool, SegmentPool::new());
        *THREAD_POOL_POOL_GUARD.p() = true;
    }
    *THREAD_POOL_POOL.p()
}

/// Deliberately leaked: an arena with static storage duration may be
/// destroyed after the thread's thread_local objects, and must still find
/// a live pool. Threads are long-lived in redline, so nothing accumulates.
rt::thread_local! { pub static THREAD_POOL_POOL: *mut SegmentPool; }

rt::thread_local! { pub static THREAD_POOL_POOL_GUARD: bool; }

impl Arena {
    pub unsafe fn destroy(this: *mut Self) {
        let mut it = VectorArenaDestructor::rbegin(&raw mut (*this).destructors);
        while ne_ptr___wrap_iter::<*mut ArenaDestructor>(it, VectorArenaDestructor::rend(&raw mut (*this).destructors))
        {
            rt::known((*it.arrow()).destroy)((*it.arrow()).object);
            reverse_iterator::<__wrap_iter<*mut ArenaDestructor>>::inc(&raw mut it);
        }
        for segment in rt::each(
            VectorArenaSegment::begin(&raw mut (*this).segments).__i,
            VectorArenaSegment::end(&raw mut (*this).segments).__i,
        ) {
            if (*segment).size == Self::SEGMENT_SIZE {
                SegmentPool::give(thread_pool(), (*segment).memory);
            } else if !(*segment).memory.is_null() {
                rt::operator_delete((*segment).memory as *mut rt::c_void);
            }
        }
        VectorArenaDestructor::destroy(&raw mut (*this).destructors);
        VectorArenaSegment::destroy(&raw mut (*this).segments);
    }

    pub unsafe fn allocate(this: *mut Self, mut size: usize, alignment: usize) -> *mut rt::c_void {
        if size == 0 {
            size = 1;
        }
        let mut aligned =
            ((*this).cursor as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        if (*this).cursor.is_null() || aligned.wrapping_add(size) > (*this).limit as usize {
            let segment: ArenaSegment = if size.wrapping_add(alignment) <= Self::SEGMENT_SIZE {
                ArenaSegment { memory: SegmentPool::take(thread_pool()), size: Self::SEGMENT_SIZE }
            } else {
                ArenaSegment {
                    memory: rt::operator_new(rt::array_size::<i8>(size.wrapping_add(alignment), 0)) as *mut i8,
                    size: size.wrapping_add(alignment),
                }
            };
            VectorArenaSegment::push_back(&raw mut (*this).segments, segment);
            (*this).cursor = segment.memory;
            (*this).limit = (*this).cursor.add(segment.size);
            aligned = ((*this).cursor as usize).wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        }
        // Pointer arithmetic on an aligned bump allocator: the alignment is
        // computed on the integer value of the cursor, so the round-trip through
        // uintptr_t is intentional.
        (*this).cursor = aligned.wrapping_add(size) as *mut i8; // NOLINT(performance-no-int-to-ptr)
        (*this).bytes_allocated = (*this).bytes_allocated.wrapping_add(size);
        // NOLINT(performance-no-int-to-ptr)
        aligned as *mut rt::c_void
    }

    /// Copies `text` into the arena; the returned view lives as long as it.
    pub unsafe fn copy_string(
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
    ) -> basic_string_view<i8, CharTraitsI8> {
        if text.empty() {
            return basic_string_view::new();
        }
        let memory = Self::allocate(this, text.size(), 1) as *mut i8;
        memcpy(memory as *mut rt::c_void, text.data() as *const rt::c_void, text.size());
        basic_string_view::with_s(memory, text.size())
    }
}
