// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/source-positions.cc, src/torque/source-positions.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::fstream::ifstream;
use crate::lib::ios::{ios, ios_base};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add_string, add_string_copy, add_string_string, add_string_string_copy, eq, string};
use crate::lib::vector::vector;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::logging::check;
use crate::src::compiler::operator::OpShl;
use crate::src::torque::copies::src::base::contextual::{
    CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE, CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP,
};
use crate::src::torque::utils::{MessageBuilder, error_2, string_ends_with, string_starts_with};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn eq(self, other: Ptr<Self>) -> bool {
        if self.offset == Self::UNKNOWN_OFFSET || other.offset == Self::UNKNOWN_OFFSET {
            return self.line == other.line && self.column == other.column;
        }
        rt::dcheck!((self.offset == other.offset) == (self.line == other.line && self.column == other.column));
        self.offset == other.offset
    }

    #[inline]
    pub unsafe fn ne(self, other: Ptr<Self>) -> bool { !self.eq(other) }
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
    pub unsafe fn is_valid(&self) -> bool { self.source.is_valid() && self.start.offset >= 0 && self.end.offset >= 0 }

    #[inline]
    pub unsafe fn compare_start_ignore_column(&self, pos: Ptr<Self>) -> bool {
        self.start.line == pos.start.line && self.source.eq(pos.source) != 0
    }

    #[inline]
    pub unsafe fn contains(&self, pos: LineAndColumn) -> bool {
        if pos.line < self.start.line || pos.line > self.end.line {
            return false;
        }
        if pos.line == self.start.line && pos.column < self.start.column {
            return false;
        }
        if pos.line == self.end.line && pos.column >= self.end.column {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn eq(&self, pos: Ptr<Self>) -> bool {
        self.source.eq(pos.source) != 0 && self.start.eq(pos.start.p()) && self.end.eq(pos.end.p())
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { sources: vector::new_copy_3(other.sources.p()), v8_root: string::new_copy(other.v8_root.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { sources: vector::new_move(other.sources.p()), v8_root: string::new_move(other.v8_root.p()) }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.sources.assign_value_vector_3(other.sources.p());
        self.v8_root.assign_str_str_2(other.v8_root.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.v8_root.destroy();
        self.sources.destroy_4();
    }
}

rt::forward!(SourceFileMap as NewWithZone<Ptr<SourceFileMap>, false, (), (), (), false>: new(other: Ptr<SourceFileMap>) -> Self = Self::new_copy);

impl SourceFileMap {
    #[inline]
    pub unsafe fn new(v8_root: Ptr<string>) -> Self {
        Self { sources: vector::new(), v8_root: string::new_move(v8_root) }
    }
}

impl rt::Destroy for SourceFileMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceFileMap) { SourceFileMap::destroy(&*this) }
}

#[inline]
pub unsafe fn position_as_string(ret: Ptr<string>, pos: SourcePosition) {
    {
        rt::temp!(t, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        add_string_string(
            ret,
            {
                add_string(
                    t_4.p(),
                    {
                        add_string_string(
                            t_2.p(),
                            {
                                add_string_copy(t.p(), SourceFileMap::path_from_v8_root(pos.source), c":".p());
                                t.live()
                            },
                            {
                                to_string(t_3.p().raw(), pos.start.line.wrapping_add(1));
                                t_3.live()
                            },
                        );
                        t_2.live()
                    },
                    c":".p(),
                );
                t_4.live()
            },
            {
                to_string(t_5.p().raw(), pos.start.column.wrapping_add(1));
                t_5.live()
            },
        );
    }
}

#[inline]
pub unsafe fn print_source_position(out: Ptr<ostream>, pos: SourcePosition) -> Ptr<ostream> {
    print_str(
        print_str(
            print_string(print_str(out, c"https://crsrc.org/c/v8/".p()), SourceFileMap::path_from_v8_root(pos.source)),
            c"?l=".p(),
        )
        .shl_i32(pos.start.line.wrapping_add(1)),
        c"&c=".p(),
    )
    .shl_i32(pos.start.column.wrapping_add(1))
}

rt::forward!(Ptr<ostream> as OpShl<SourcePosition>: op_shl(out: Self, pos: SourcePosition) -> Self = print_source_position);

impl ContextualVariable<CurrentSourceFile, SourceId> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> Ptr<Ptr<ContextualVariableScope<CurrentSourceFile, SourceId>>> {
        CONTEXTUAL_VARIABLE_TOP_CURRENT_SOURCE_FILE.p()
    }
}

impl ContextualVariable<SourceFileMap, SourceFileMap> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `exported_top()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn exported_top() -> Ptr<Ptr<ContextualVariableScope<SourceFileMap, SourceFileMap>>> {
        CONTEXTUAL_VARIABLE_TOP_SOURCE_FILE_MAP.p()
    }
}

impl SourceFileMap {
    pub unsafe fn path_from_v8_root(file: SourceId) -> Ptr<string> {
        check!(file.is_valid(), c"file.IsValid()");
        ContextualVariable::<Self, Self>::get().sources.index_mut(file.id as usize)
    }

    pub unsafe fn absolute_path(ret: Ptr<string>, file: SourceId) {
        let root_path: Ptr<string> = Self::path_from_v8_root(file);
        if string_starts_with(
            root_path,
            Ptr::to(&mut rt::scoped(string::with_value(c"file://".p(), rt::zeroed!(allocator<i8>))).0),
        ) {
            *ret.m() = string::new_copy(root_path);
            return;
        }
        {
            rt::temp!(t, string);
            add_string_string_copy(
                ret,
                {
                    add_string_copy(t.p(), ContextualVariable::<Self, Self>::get().v8_root.p(), c"/".p());
                    t.live()
                },
                Self::path_from_v8_root(file),
            );
        }
    }

    pub unsafe fn path_from_v8_root_without_extension(ret: Ptr<string>, file: SourceId) {
        *ret.m() = string::new_copy(Self::path_from_v8_root(file));
        let _path_from_root = rt::guard(ret);
        if !string_ends_with(
            ret,
            Ptr::to(&mut rt::scoped(string::with_value(c".tq".p(), rt::zeroed!(allocator<i8>))).0),
        ) {
            {
                rt::temp!(t, MessageBuilder);
                {
                    ({
                        error_2::<Ptr<string>, 17, _>(t.p(), Ptr::new(rt::literal(b"Not a .tq file: \0")), ret);
                        t.live()
                    })
                    .throw();
                    return rt::nothing();
                }
            }
        }
        ret.resize(ret.size().wrapping_sub(3));
        core::mem::forget(_path_from_root);
    }

    pub unsafe fn add_source(path: Ptr<string>) -> SourceId {
        ContextualVariable::<Self, Self>::get().sources.push_back_move_3(path);
        SourceId::new((ContextualVariable::<Self, Self>::get().sources.size() as i32).wrapping_sub(1))
    }

    pub unsafe fn get_source_id(path: Ptr<string>) -> SourceId {
        for i in 0..ContextualVariable::<Self, Self>::get().sources.size() {
            if eq(ContextualVariable::<Self, Self>::get().sources.index_mut(i), path) {
                return SourceId::new(i as i32);
            }
        }
        SourceId::invalid()
    }

    pub unsafe fn all_sources(ret: Ptr<vector<SourceId, allocator<SourceId>>>) {
        // The layout loader registers C++ headers to locate Torque snippets in
        // V8_TQ_* annotation arguments, such as type overrides, array extents, and
        // tail sections. They provide diagnostic positions, not Torque compilation
        // units, and must not produce per-source generated files.
        let self_: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        ret.reserve_3(self_.sources.size() as i32 as usize);
        let mut i: i32 = 0;
        while i < self_.sources.size() as i32 {
            if string_ends_with(
                self_.sources.index_mut(i as usize),
                Ptr::to(&mut rt::scoped(string::with_value(c".tq".p(), rt::zeroed!(allocator<i8>))).0),
            ) {
                ret.push_back_move_4(SourceId::new(i));
            }
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn file_relative_to_v8_root_exists(path: Ptr<string>) -> bool {
        let mut file = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string_string_copy(
                file.p(),
                {
                    add_string_copy(t.p(), ContextualVariable::<Self, Self>::get().v8_root.p(), c"/".p());
                    t.live()
                },
                path,
            );
        }
        let _file = rt::guard(file.p());
        rt::local!(stream, ifstream);
        stream.construct_with_value_string(file.p(), ios_base::IN);
        let _stream = rt::guard(stream);
        rt::virtual_base::<ifstream, ios>(stream, -3).good()
    }
}
