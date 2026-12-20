// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/source-positions.cc, src/torque/source-positions.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
    string,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::copies::lib::__vector::vector::vector_SourceId;
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_CurrentSourceFile_SourceId, ContextualVariable_CurrentSourceFile_SourceId_Scope,
    ContextualVariable_CurrentSourceFile_SourceId_top_, ContextualVariable_SourceFileMap_SourceFileMap,
    ContextualVariable_SourceFileMap_SourceFileMap_Scope, ContextualVariable_SourceFileMap_SourceFileMap_top_,
};
use crate::src::torque::utils::{
    MessageBuilder, StringEndsWith, StringStartsWith,
    torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_be32c,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

impl ContextualVariable_CurrentSourceFile_SourceId {
    pub unsafe fn ExportedTop() -> *mut *mut ContextualVariable_CurrentSourceFile_SourceId_Scope {
        ContextualVariable_CurrentSourceFile_SourceId_top_.p()
    }
}

impl ContextualVariable_SourceFileMap_SourceFileMap {
    pub unsafe fn ExportedTop() -> *mut *mut ContextualVariable_SourceFileMap_SourceFileMap_Scope {
        ContextualVariable_SourceFileMap_SourceFileMap_top_.p()
    }
}

impl SourceFileMap {
    // static
    pub unsafe fn PathFromV8Root(file: SourceId) -> *const string {
        rt::check!(file.IsValid(), V8_Fatal, c"file.IsValid()");
        vector_string::__Cr_op_index_usize_17402(
            &raw mut (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).sources_,
            file.id_ as usize,
        )
    }

    // static
    pub unsafe fn AbsolutePath(ret: *mut string, file: SourceId) {
        let root_path: *const string = Self::PathFromV8Root(file);
        if {
            rt::temp!(t_1, string);
            StringStartsWith(root_path, {
                string::ctor_0(t_1.p(), c"file://".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        } {
            string::__Cr_ctor_string_ref_366d5(ret, root_path);
            return;
        }
        {
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_2.p(),
                        &raw const (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).v8_root_,
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                Self::PathFromV8Root(file),
            );
        }
    }

    // static
    pub unsafe fn PathFromV8RootWithoutExtension(ret: *mut string, file: SourceId) {
        string::__Cr_ctor_string_ref_366d5(ret, Self::PathFromV8Root(file));
        let _path_from_root = rt::guard(ret);
        if {
            rt::temp!(t_1, string);
            !StringEndsWith(ret, {
                string::ctor_0(t_1.p(), c".tq".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            })
        } {
            {
                rt::temp!(t_2, MessageBuilder);
                {
                    MessageBuilder::Throw({
                        torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_80_be32c(
                            t_2.p(),
                            c"Not a .tq file: ".as_ptr() as *const [i8; 17],
                            ret,
                        );
                        t_2.live()
                    });
                    return rt::nothing();
                }
            }
        }
        string::resize(ret, string::size(ret).wrapping_sub(3));
        _path_from_root.forget();
    }

    // static
    pub unsafe fn AddSource(path: *mut string) -> SourceId {
        vector_string::__Cr_push_back_string_ref_dcb97(
            &raw mut (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).sources_,
            path,
        );
        SourceId::new(
            (vector_string::__Cr_size_const_63bba(
                &raw const (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).sources_,
            ) as i32)
                .wrapping_sub(1),
        )
    }

    // static
    pub unsafe fn GetSourceId(path: *const string) -> SourceId {
        let mut i: usize = 0;
        while i < vector_string::__Cr_size_const_63bba(
            &raw const (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).sources_,
        ) {
            if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                vector_string::__Cr_op_index_usize_17402(
                    &raw mut (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).sources_,
                    i,
                ),
                path,
            ) {
                return SourceId::new(i as i32);
            }
            i = i.wrapping_add(1);
        }
        SourceId::Invalid()
    }

    // static
    pub unsafe fn AllSources(ret: *mut vector_SourceId) {
        // The layout loader registers C++ headers to locate Torque snippets in
        // V8_TQ_* annotation arguments, such as type overrides, array extents, and
        // tail sections. They provide diagnostic positions, not Torque compilation
        // units, and must not produce per-source generated files.
        let self_: *mut Self = ContextualVariable_SourceFileMap_SourceFileMap::Get();
        *ret = vector_SourceId::new();
        let _result = rt::guard(ret);
        vector_SourceId::reserve(
            ret,
            vector_string::__Cr_size_const_63bba(&raw const (*self_).sources_) as i32 as usize,
        );
        let mut i: i32 = 0;
        while i < vector_string::__Cr_size_const_63bba(&raw const (*self_).sources_) as i32 {
            if {
                rt::temp!(t_1, string);
                StringEndsWith(vector_string::__Cr_op_index_usize_17402(&raw mut (*self_).sources_, i as usize), {
                    string::ctor_0(t_1.p(), c".tq".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                })
            } {
                vector_SourceId::__Cr_push_back_SourceId_ref_ebef0(ret, &mut SourceId::new(i));
            }
            i = i.wrapping_add(1);
        }
        _result.forget();
    }

    // static
    pub unsafe fn FileRelativeToV8RootExists(path: *const string) -> bool {
        let mut file = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                &raw mut file,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_1.p(),
                        &raw const (*ContextualVariable_SourceFileMap_SourceFileMap::Get()).v8_root_,
                        c"/".as_ptr(),
                    );
                    t_1.live()
                },
                path,
            );
        }
        let _file = rt::guard(&raw mut file);
        rt::large!(stream, ifstream);
        ifstream::ctor_string_ref(stream, &raw const file, ios_base::in_);
        let _stream = rt::guard(stream);
        ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceId {
    pub id_: i32,
}

impl SourceId {
    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new(-1) }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.id_ != -1 }

    #[inline]
    pub unsafe fn op_eq(self, s: Self) -> i32 { (self.id_ == s.id_) as i32 }

    #[inline]
    pub unsafe fn op_lt(self, s: Self) -> bool { self.id_ < s.id_ }

    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id_: id } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineAndColumn {
    pub offset: i32,
    pub line: i32,
    pub column: i32,
}

impl LineAndColumn {
    pub const kUnknownOffset: i32 = -1;

    #[inline]
    pub unsafe fn Invalid() -> Self { Self { offset: -1, line: -1, column: -1 } }

    #[inline]
    pub unsafe fn WithUnknownOffset(line: i32, column: i32) -> Self {
        Self { offset: Self::kUnknownOffset, line, column }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: *const Self) -> bool {
        if self.offset == Self::kUnknownOffset || (*other).offset == Self::kUnknownOffset {
            return self.line == (*other).line && self.column == (*other).column;
        }
        self.offset == (*other).offset
    }

    #[inline]
    pub unsafe fn op_ne(self, other: *const Self) -> bool { !self.op_eq(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePosition {
    pub source: SourceId,
    pub start: LineAndColumn,
    pub end: LineAndColumn,
}

impl SourcePosition {
    #[inline]
    pub unsafe fn Invalid() -> Self {
        let pos = Self { source: SourceId::Invalid(), start: LineAndColumn::Invalid(), end: LineAndColumn::Invalid() };
        pos
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        (*this).source.IsValid() && (*this).start.offset >= 0 && (*this).end.offset >= 0
    }

    #[inline]
    pub unsafe fn CompareStartIgnoreColumn(this: *const Self, pos: *const Self) -> bool {
        (*this).start.line == (*pos).start.line && (*this).source.op_eq((*pos).source) != 0
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, pos: LineAndColumn) -> bool {
        if pos.line < (*this).start.line || pos.line > (*this).end.line {
            return false;
        }
        if pos.line == (*this).start.line && pos.column < (*this).start.column {
            return false;
        }
        if pos.line == (*this).end.line && pos.column >= (*this).end.column {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, pos: *const Self) -> bool {
        (*this).source.op_eq((*pos).source) != 0
            && (*this).start.op_eq(&raw const (*pos).start)
            && (*this).end.op_eq(&raw const (*pos).end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceFileMap {
    pub sources_: vector_string,
    pub v8_root_: string,
}

impl rt::Destroy for SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceFileMap) { SourceFileMap::dtor(this) }
}

impl SourceFileMap {
    #[inline]
    pub unsafe fn torque_ctor_SourceFileMap_ref_aadbc(this: *mut Self, p1: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).sources_, &raw const (*p1).sources_);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).v8_root_, &raw const (*p1).v8_root_);
    }

    #[inline]
    pub unsafe fn torque_ctor_SourceFileMap_ref_92e56(this: *mut Self, p1: *mut Self) {
        (*this).sources_ = vector_string::__Cr_new_vector_string_ref_06d32(&raw mut (*p1).sources_);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).v8_root_, &raw mut (*p1).v8_root_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        vector_string::__Cr_op_assign_vector_string_ref_2149a(&raw mut (*this).sources_, &raw const (*p1).sources_);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).v8_root_, &raw const (*p1).v8_root_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).v8_root_);
        vector_string::__Cr_dtor_81355(&raw mut (*this).sources_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, v8_root: *mut string) {
        (*this).sources_ = vector_string::__Cr_new_47bef();
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).v8_root_, v8_root);
    }
}

#[inline]
pub unsafe fn PositionAsString(ret: *mut string, pos: SourcePosition) {
    {
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        rt::temp!(t_5, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_3.p(),
                                    SourceFileMap::PathFromV8Root(pos.source),
                                    c":".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                to_string_i32(t_4.p(), pos.start.line.wrapping_add(1));
                                t_4.live()
                            },
                        );
                        t_2.live()
                    },
                    c":".as_ptr(),
                );
                t_1.live()
            },
            {
                to_string_i32(t_5.p(), pos.start.column.wrapping_add(1));
                t_5.live()
            },
        );
    }
}

#[inline]
pub unsafe fn op_shl(out: *mut ostream, pos: SourcePosition) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(out, c"https://crsrc.org/c/v8/".as_ptr()),
                        SourceFileMap::PathFromV8Root(pos.source),
                    ),
                    c"?l=".as_ptr(),
                ),
                pos.start.line.wrapping_add(1),
            ),
            c"&c=".as_ptr(),
        ),
        pos.start.column.wrapping_add(1),
    )
}
