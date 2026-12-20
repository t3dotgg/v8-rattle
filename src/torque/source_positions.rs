// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/source-positions.cc, src/torque/source-positions.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{add_move, add_move_move, add_move_str, add_str_string, basic_string, eq};
use crate::lib::vector::{VectorSourceId, VectorStringAllocator};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::logging::check;
use crate::src::torque::copies::src::base::contextual::{
    CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE, CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP,
};
use crate::src::torque::utils::{MessageBuilder, error_i8_5, string_ends_with, string_starts_with};
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceId {
    pub id: i32,
}

impl SourceId {
    #[inline]
    pub unsafe fn invalid() -> Self { Self::new(-1) }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.id != -1 }

    #[inline]
    pub unsafe fn eq(self, s: Self) -> i32 { (self.id == s.id) as i32 }

    #[inline]
    pub unsafe fn lt(self, s: Self) -> bool { self.id < s.id }

    #[inline]
    pub unsafe fn new(id: i32) -> Self { Self { id } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineAndColumn {
    pub offset: i32,
    pub line: i32,
    pub column: i32,
}

impl LineAndColumn {
    pub const UNKNOWN_OFFSET: i32 = -1;

    #[inline]
    pub unsafe fn invalid() -> Self { Self { offset: -1, line: -1, column: -1 } }

    #[inline]
    pub unsafe fn with_unknown_offset(line: i32, column: i32) -> Self {
        Self { offset: Self::UNKNOWN_OFFSET, line, column }
    }

    #[inline]
    pub unsafe fn eq(self, other: *const Self) -> bool {
        if self.offset == Self::UNKNOWN_OFFSET || (*other).offset == Self::UNKNOWN_OFFSET {
            return self.line == (*other).line && self.column == (*other).column;
        }
        self.offset == (*other).offset
    }

    #[inline]
    pub unsafe fn ne(self, other: *const Self) -> bool { !self.eq(other) }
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
    pub unsafe fn invalid() -> Self {
        let pos = Self { source: SourceId::invalid(), start: LineAndColumn::invalid(), end: LineAndColumn::invalid() };
        pos
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        (*this).source.is_valid() && (*this).start.offset >= 0 && (*this).end.offset >= 0
    }

    #[inline]
    pub unsafe fn compare_start_ignore_column(this: *const Self, pos: *const Self) -> bool {
        (*this).start.line == (*pos).start.line && (*this).source.eq((*pos).source) != 0
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, pos: LineAndColumn) -> bool {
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
    pub unsafe fn eq(this: *const Self, pos: *const Self) -> bool {
        (*this).source.eq((*pos).source) != 0
            && (*this).start.eq(&raw const (*pos).start)
            && (*this).end.eq(&raw const (*pos).end)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentSourceFile {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CurrentSourcePosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceFileMap {
    pub sources: VectorStringAllocator,
    pub v8_root: basic_string<i8>,
}

impl SourceFileMap {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorStringAllocator::construct_copy_3(&raw mut (*this).sources, &raw const (*p1).sources);

        <basic_string<i8>>::construct_copy(&raw mut (*this).v8_root, &raw const (*p1).v8_root);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).sources = VectorStringAllocator::new_move(&raw mut (*p1).sources);
        <basic_string<i8>>::construct_move(&raw mut (*this).v8_root, &raw mut (*p1).v8_root);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        VectorStringAllocator::assign_x_vector_5(&raw mut (*this).sources, &raw const (*p1).sources);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).v8_root, &raw const (*p1).v8_root);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).v8_root);
        VectorStringAllocator::destroy_8(&raw mut (*this).sources);
    }
}

impl ConstructCopy<*const SourceFileMap, 0, (), (), (), (), (), (), (), (), (), (), 0> for SourceFileMap {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { SourceFileMap::construct_copy(this, p1) }
}

impl ConstructCopy<*mut SourceFileMap, 0, (), (), (), (), (), (), (), (), (), (), 0> for SourceFileMap {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SourceFileMap::construct_move(this, p1) }
}

impl AssignMove<*const SourceFileMap, (), ()> for SourceFileMap {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { SourceFileMap::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SourceFileMap::destroy(this) }
}

impl SourceFileMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, v8_root: *mut basic_string<i8>) {
        (*this).sources = VectorStringAllocator::new();

        <basic_string<i8>>::construct_move(&raw mut (*this).v8_root, v8_root);
    }
}

impl rt::Destroy for SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceFileMap) { SourceFileMap::destroy(this) }
}

#[inline]
pub unsafe fn position_as_string(ret: *mut basic_string<i8>, pos: SourcePosition) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        add_move_move(
            ret,
            {
                add_move_str(
                    t_4.p(),
                    {
                        add_move_move(
                            t_2.p(),
                            {
                                add_str_string(t.p(), SourceFileMap::path_from_v8_root(pos.source), c":".as_ptr());
                                t.live()
                            },
                            {
                                to_string(t_3.p(), pos.start.line.wrapping_add(1));
                                t_3.live()
                            },
                        );
                        t_2.live()
                    },
                    c":".as_ptr(),
                );
                t_4.live()
            },
            {
                to_string(t_5.p(), pos.start.column.wrapping_add(1));
                t_5.live()
            },
        );
    }
}

#[inline]
pub unsafe fn print_source_position(out: *mut basic_ostream, pos: SourcePosition) -> *mut basic_ostream {
    basic_ostream::shl_i32(
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    print_string(
                        print_str(out, c"https://crsrc.org/c/v8/".as_ptr()),
                        SourceFileMap::path_from_v8_root(pos.source),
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

impl PrintOpcode<SourcePosition> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(out: Self, pos: SourcePosition) -> Self { print_source_position(out, pos) }
}

impl ContextualVariable<CurrentSourceFile, SourceId> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScope<CurrentSourceFile, SourceId> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE.p()
    }
}

impl ContextualVariable<SourceFileMap, SourceFileMap> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> *mut *mut ContextualVariableScope<SourceFileMap, SourceFileMap> {
        CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP.p()
    }
}

impl SourceFileMap {
    pub unsafe fn path_from_v8_root(file: SourceId) -> *const basic_string<i8> {
        check!(file.is_valid(), c"file.IsValid()");
        VectorStringAllocator::index(&raw mut (*ContextualVariable::<Self, Self>::get()).sources, file.id as usize)
    }

    pub unsafe fn absolute_path(ret: *mut basic_string<i8>, file: SourceId) {
        let root_path: *const basic_string<i8> = Self::path_from_v8_root(file);
        if {
            rt::temp!(t, basic_string<i8>);
            string_starts_with(root_path, {
                <basic_string<i8>>::construct_with_s(t.p(), c"file://".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        } {
            <basic_string<i8>>::construct_copy(ret, root_path);
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                ret,
                {
                    add_str_string(t.p(), &raw const (*ContextualVariable::<Self, Self>::get()).v8_root, c"/".as_ptr());
                    t.live()
                },
                Self::path_from_v8_root(file),
            );
        }
    }

    pub unsafe fn path_from_v8_root_without_extension(ret: *mut basic_string<i8>, file: SourceId) {
        <basic_string<i8>>::construct_copy(ret, Self::path_from_v8_root(file));
        let _path_from_root = rt::guard(ret);
        if {
            rt::temp!(t, basic_string<i8>);
            !string_ends_with(ret, {
                <basic_string<i8>>::construct_with_s(t.p(), c".tq".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        } {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error_i8_5::<17, *mut basic_string<i8>, *mut basic_string<i8>>(
                            t.p(),
                            rt::literal(b"Not a .tq file: \0"),
                            ret,
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        <basic_string<i8>>::resize(ret, <basic_string<i8>>::size(ret).wrapping_sub(3));
        core::mem::forget(_path_from_root);
    }

    pub unsafe fn add_source(path: *mut basic_string<i8>) -> SourceId {
        VectorStringAllocator::push_back_move_move_8(&raw mut (*ContextualVariable::<Self, Self>::get()).sources, path);
        SourceId::new(
            (VectorStringAllocator::size(&raw const (*ContextualVariable::<Self, Self>::get()).sources) as i32)
                .wrapping_sub(1),
        )
    }

    pub unsafe fn get_source_id(path: *const basic_string<i8>) -> SourceId {
        for i in 0..VectorStringAllocator::size(&raw const (*ContextualVariable::<Self, Self>::get()).sources) {
            if eq(VectorStringAllocator::index(&raw mut (*ContextualVariable::<Self, Self>::get()).sources, i), path) {
                return SourceId::new(i as i32);
            }
        }
        SourceId::invalid()
    }

    pub unsafe fn all_sources(ret: *mut VectorSourceId) {
        // The layout loader registers C++ headers to locate Torque snippets in
        // V8_TQ_* annotation arguments, such as type overrides, array extents, and
        // tail sections. They provide diagnostic positions, not Torque compilation
        // units, and must not produce per-source generated files.
        let self_: *mut Self = ContextualVariable::<Self, Self>::get();
        *ret = VectorSourceId::new();
        let _result = rt::guard(ret);
        VectorSourceId::reserve_4(ret, VectorStringAllocator::size(&raw const (*self_).sources) as i32 as usize);
        let mut i: i32 = 0;
        while i < VectorStringAllocator::size(&raw const (*self_).sources) as i32 {
            if {
                rt::temp!(t, basic_string<i8>);
                string_ends_with(VectorStringAllocator::index(&raw mut (*self_).sources, i as usize), {
                    <basic_string<i8>>::construct_with_s(t.p(), c".tq".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })
            } {
                VectorSourceId::push_back_move_move_5(ret, SourceId::new(i));
            }
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn file_relative_to_v8_root_exists(path: *const basic_string<i8>) -> bool {
        let mut file = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                &raw mut file,
                {
                    add_str_string(t.p(), &raw const (*ContextualVariable::<Self, Self>::get()).v8_root, c"/".as_ptr());
                    t.live()
                },
                path,
            );
        }
        let _file = rt::guard(&raw mut file);
        rt::local!(stream, basic_ifstream);
        basic_ifstream::construct_with_s_string(stream, &raw const file, ios_base::IN);
        let _stream = rt::guard(stream);
        basic_ios::good(rt::virtual_base_const::<basic_ifstream, basic_ios>(stream, -3))
    }
}
