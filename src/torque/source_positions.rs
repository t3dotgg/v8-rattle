// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/source-positions.cc, src/torque/source-positions.h

use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str_string, eq, string};
use crate::lib::vector::vector;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::logging::check;
use crate::src::compiler::operator::PrintOpcode;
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
    pub sources: vector<string, allocator<string>>,
    pub v8_root: string,
}

impl SourceFileMap {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            sources: vector::<string, allocator<string>>::new_copy_3(&raw const (*other).sources),
            v8_root: string::new_copy(&raw const (*other).v8_root),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            sources: vector::<string, allocator<string>>::new_move(&raw mut (*other).sources),
            v8_root: string::new_move(&raw mut (*other).v8_root),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        vector::<string, allocator<string>>::assign_x_vector_3(&raw mut (*this).sources, &raw const (*other).sources);
        string::assign_str_str_2(&raw mut (*this).v8_root, &raw const (*other).v8_root);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).v8_root);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).sources);
    }
}

rt::forward!(SourceFileMap as NewWithZone<*const SourceFileMap, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(SourceFileMap as NewWithZone<*mut SourceFileMap, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(SourceFileMap as AssignMove<*const SourceFileMap, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(SourceFileMap as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl SourceFileMap {
    #[inline]
    pub unsafe fn new(v8_root: *mut string) -> Self {
        Self { sources: vector::<string, allocator<string>>::new(), v8_root: string::new_move(v8_root) }
    }
}

impl rt::Destroy for SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceFileMap) { SourceFileMap::destroy(this) }
}

#[inline]
pub unsafe fn position_as_string(ret: *mut string, pos: SourcePosition) {
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        add(
            ret,
            {
                add_str_string(
                    t_4.p(),
                    {
                        add(
                            t_2.p(),
                            {
                                add_copy_copy_str(t.p(), SourceFileMap::path_from_v8_root(pos.source), c":".as_ptr());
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
pub unsafe fn print_source_position(out: *mut ostream, pos: SourcePosition) -> *mut ostream {
    ostream::shl_i32(
        print_str(
            ostream::shl_i32(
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

rt::forward!(*mut ostream as PrintOpcode<SourcePosition>: print_opcode(out: Self, pos: SourcePosition) -> Self = print_source_position);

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
    pub unsafe fn path_from_v8_root(file: SourceId) -> *const string {
        check!(file.is_valid(), c"file.IsValid()");
        vector::<string, allocator<string>>::index_mut(
            &raw mut (*ContextualVariable::<Self, Self>::get()).sources,
            file.id as usize,
        )
    }

    pub unsafe fn absolute_path(ret: *mut string, file: SourceId) {
        let root_path: *const string = Self::path_from_v8_root(file);
        if string_starts_with(root_path, &rt::scoped(string::with_s(c"file://".as_ptr(), rt::zeroed!(allocator<i8>))).0)
        {
            *ret = string::new_copy(root_path);
            return;
        }
        {
            rt::temp!(t, string);
            add_copy(
                ret,
                {
                    add_copy_copy_str(
                        t.p(),
                        &raw const (*ContextualVariable::<Self, Self>::get()).v8_root,
                        c"/".as_ptr(),
                    );
                    t.live()
                },
                Self::path_from_v8_root(file),
            );
        }
    }

    pub unsafe fn path_from_v8_root_without_extension(ret: *mut string, file: SourceId) {
        *ret = string::new_copy(Self::path_from_v8_root(file));
        let _path_from_root = rt::guard(ret);
        if !string_ends_with(ret, &rt::scoped(string::with_s(c".tq".as_ptr(), rt::zeroed!(allocator<i8>))).0) {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error_i8_5::<17, *mut string, *mut string>(t.p(), rt::literal(b"Not a .tq file: \0"), ret);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        string::resize(ret, string::size(ret).wrapping_sub(3));
        core::mem::forget(_path_from_root);
    }

    pub unsafe fn add_source(path: *mut string) -> SourceId {
        vector::<string, allocator<string>>::push_back_move_5(
            &raw mut (*ContextualVariable::<Self, Self>::get()).sources,
            path,
        );
        SourceId::new(
            (vector::<string, allocator<string>>::size(&raw const (*ContextualVariable::<Self, Self>::get()).sources)
                as i32)
                .wrapping_sub(1),
        )
    }

    pub unsafe fn get_source_id(path: *const string) -> SourceId {
        for i in
            0..vector::<string, allocator<string>>::size(&raw const (*ContextualVariable::<Self, Self>::get()).sources)
        {
            if eq(
                vector::<string, allocator<string>>::index_mut(
                    &raw mut (*ContextualVariable::<Self, Self>::get()).sources,
                    i,
                ),
                path,
            ) {
                return SourceId::new(i as i32);
            }
        }
        SourceId::invalid()
    }

    pub unsafe fn all_sources(ret: *mut vector<SourceId, allocator<SourceId>>) {
        // The layout loader registers C++ headers to locate Torque snippets in
        // V8_TQ_* annotation arguments, such as type overrides, array extents, and
        // tail sections. They provide diagnostic positions, not Torque compilation
        // units, and must not produce per-source generated files.
        let self_: *mut Self = ContextualVariable::<Self, Self>::get();
        *ret = vector::<SourceId, allocator<SourceId>>::new();
        let _result = rt::guard(ret);
        vector::<SourceId, allocator<SourceId>>::reserve_5(
            ret,
            vector::<string, allocator<string>>::size(&raw const (*self_).sources) as i32 as usize,
        );
        let mut i: i32 = 0;
        while i < vector::<string, allocator<string>>::size(&raw const (*self_).sources) as i32 {
            if string_ends_with(
                vector::<string, allocator<string>>::index_mut(&raw mut (*self_).sources, i as usize),
                &rt::scoped(string::with_s(c".tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            ) {
                vector::<SourceId, allocator<SourceId>>::push_back_move_7(ret, SourceId::new(i));
            }
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn file_relative_to_v8_root_exists(path: *const string) -> bool {
        let mut file = rt::room!(string);
        {
            rt::temp!(t, string);
            add_copy(
                &raw mut file,
                {
                    add_copy_copy_str(
                        t.p(),
                        &raw const (*ContextualVariable::<Self, Self>::get()).v8_root,
                        c"/".as_ptr(),
                    );
                    t.live()
                },
                path,
            );
        }
        let _file = rt::guard(&raw mut file);
        rt::local!(stream, ifstream);
        ifstream::construct_with_s_string(stream, &raw const file, ios_base::IN);
        let _stream = rt::guard(stream);
        ios::good(rt::virtual_base_const::<ifstream, ios>(stream, -3))
    }
}
