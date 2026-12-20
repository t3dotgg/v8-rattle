// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::left;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{CharTraitsI8, string};
use crate::src::base::logging::Shl;
use crate::src::base::string_format::PrintArrayType;
use crate::src::compiler::operator::PrintOpcode;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
#[cfg(feature = "v8")]
use crate::src::copies::lib::ostream::{endl, print_i8};
#[cfg(feature = "v8")]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::{
    MaglevGraphLabeller, PrintNode, PrintNodeLabel, get_current_graph_labeller, print_print_node,
    print_print_node_label,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    ControlNode, Node, NodeBase, VirtualObject, VirtualObjectList, VirtualObjectListIterator,
};
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::StdoutStream;
use rt::offset_of;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TraceColor {
    White = 97,
    Reset = 0,
    Gray = 90,
    Red = 91,
    Green = 92,
    Yellow = 93,
    Blue = 94,
    Magenta = 95,
    Cyan = 96,
    DarkGray = 30,
    DarkRed = 31,
    DarkGreen = 32,
    DarkYellow = 33,
    DarkBlue = 34,
    DarkMagenta = 35,
    DarkCyan = 36,
    LightGray = 37,
    Bold = 1,
    Dim = 2,
}

impl TraceColor {
    pub const INFO: Self = Self::LightGray;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_trace_color(os: *mut ostream, color: TraceColor) -> *mut ostream {
    if V8_FLAGS.log_colour.to_bool() {
        print_str(ostream::shl_i32(print_str(os, c"\x1b[".as_ptr()), color as i32), c"m".as_ptr());
    }
    os
}

#[cfg(feature = "v8")]
rt::forward!(*mut ostream as PrintOpcode<TraceColor>: print_opcode(os: Self, color: TraceColor) -> Self = print_trace_color);

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBytecode {
    pub iterator: *mut BytecodeArrayIterator,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceVirtualObjects {
    pub virtual_objects: *const VirtualObjectList,
}

/// Trace graph building helpers.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewNode {
    pub node: *mut Node,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewControlNode {
    pub node: *mut ControlNode,
}

/// Trace inlining helpers.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracePush {
    pub shared: SharedFunctionInfoRef,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTry {
    pub shared: SharedFunctionInfoRef,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceSkip {
    pub shared: SharedFunctionInfoRef,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInlineEager {
    pub shared: SharedFunctionInfoRef,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInline {
    pub shared: SharedFunctionInfoRef,
}

/// Random helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceIdent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewline {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracer {
    pub info: *const MaglevCompilationInfo,
    pub cached_prefix: string,
}

#[cfg(feature = "v8")]
impl Tracer {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { info: (*other).info, cached_prefix: string::new_move(&raw mut (*other).cached_prefix) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).cached_prefix); }

    #[inline]
    pub unsafe fn new(info: *const MaglevCompilationInfo) -> Self {
        let mut this = Self { info, cached_prefix: string::new() };
        rt::object!(ss = stringstream::construct());
        if V8_FLAGS.trace_with_compilation_id.to_bool() {
            print_trace_color(
                print_str(
                    ostream::shl_u16(
                        print_str(
                            print_trace_color(
                                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                TraceColor::Gray,
                            ),
                            if MaglevCompilationInfo::is_turbolev(info) { c"[TLV:".as_ptr() } else { c"[ML:".as_ptr() },
                        ),
                        MaglevCompilationInfo::trace_id(info),
                    ),
                    c"] ".as_ptr(),
                ),
                TraceColor::Reset,
            );
        }
        {
            rt::temp!(t, string);
            stringstream::str(t.p(), ss);
            string::assign_move(&raw mut this.cached_prefix, t.live());
        }
        this
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *const MaglevCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { MaglevCompilationInfo::is_tracing_enabled((*this).info) }
}

#[cfg(feature = "v8")]
impl rt::Destroy for Tracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Tracer) { Tracer::destroy(this) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceLogger {
    pub tracer: *const Tracer,
    /// StdoutStream holds a recursive mutex for its lifetime, which serializes
    /// output from concurrent compilation threads (e.g. turbolev) so that a
    /// full TRACE block is emitted atomically.
    pub os: StdoutStream,
}

#[cfg(feature = "v8")]
impl TraceLogger {
    #[inline]
    pub unsafe fn construct(this: *mut Self, tracer: *const Tracer) {
        (*this).tracer = tracer;
        StdoutStream::construct(&raw mut (*this).os);
        print_string(&raw mut (*this).os as *mut ostream, &raw const (*tracer).cached_prefix);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ostream::shl(print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Reset), Some(endl));
        StdoutStream::destroy(&raw mut (*this).os);
    }

    #[inline]
    pub unsafe fn shl_i8<const N: usize>(this: *mut Self, value: *const [i8; N]) -> *mut Self {
        print_str(&raw mut (*this).os as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy, U: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        <*mut ostream as PrintArrayType<T, U>>::print_array_type(&raw mut (*this).os as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        ostream: Shl<T>,
    {
        <ostream as Shl<T>>::shl(&raw mut (*this).os as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_4<T: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        *mut ostream: PrintIomT5<T, i8, CharTraitsI8>,
    {
        <*mut ostream as PrintIomT5<T, i8, CharTraitsI8>>::print___iom_t5(&raw mut (*this).os as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(this: *mut Self, value: T) -> *mut Self
    where
        *mut ostream: PrintOpcode<T>,
    {
        <*mut ostream as PrintOpcode<T>>::print_opcode(&raw mut (*this).os as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn shl_ptr<T: Copy>(this: *mut Self, value: *mut T) -> *mut Self {
        ostream::shl_void(&raw mut (*this).os as *mut ostream, value as *const rt::c_void);
        this
    }

    #[inline]
    pub unsafe fn shl_trace_push(this: *mut Self, tag: *const TracePush) -> *mut Self {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            ostream::shl_2(
                                print_trace_color(
                                    print_str(
                                        print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Yellow),
                                        c"➕ PUSH   ".as_ptr(),
                                    ),
                                    TraceColor::Reset,
                                ),
                                Some(left),
                            ),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).arrow().arrow(),
                    ))
                    .0,
                ),
                TraceColor::Reset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_try(this: *mut Self, tag: *const TraceTry) -> *mut Self {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            ostream::shl_2(
                                print_trace_color(
                                    print_str(
                                        print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Yellow),
                                        c"🔍 TRY    ".as_ptr(),
                                    ),
                                    TraceColor::Reset,
                                ),
                                Some(left),
                            ),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).arrow().arrow(),
                    ))
                    .0,
                ),
                TraceColor::Reset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_skip(this: *mut Self, tag: *const TraceSkip) -> *mut Self {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            ostream::shl_2(
                                print_trace_color(
                                    print_str(
                                        print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Red),
                                        c"❌ SKIP   ".as_ptr(),
                                    ),
                                    TraceColor::Reset,
                                ),
                                Some(left),
                            ),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).arrow().arrow(),
                    ))
                    .0,
                ),
                TraceColor::Reset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_inline_eager(this: *mut Self, tag: *const TraceInlineEager) -> *mut Self {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            ostream::shl_2(
                                print_trace_color(
                                    print_str(
                                        print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Green),
                                        c"⚡ INLINE ".as_ptr(),
                                    ),
                                    TraceColor::Reset,
                                ),
                                Some(left),
                            ),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).arrow().arrow(),
                    ))
                    .0,
                ),
                TraceColor::Reset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_inline(this: *mut Self, tag: *const TraceInline) -> *mut Self {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            ostream::shl_2(
                                print_trace_color(
                                    print_str(
                                        print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::Green),
                                        c"✅ INLINE ".as_ptr(),
                                    ),
                                    TraceColor::Reset,
                                ),
                                Some(left),
                            ),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::debug_name_c_str(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).arrow().arrow(),
                    ))
                    .0,
                ),
                TraceColor::Reset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_bytecode(this: *mut Self, bytecode: *const TraceBytecode) -> *mut Self {
        BytecodeArrayIterator::print_current_bytecode_to((*bytecode).iterator, &raw mut (*this).os as *mut ostream);
        this
    }

    #[inline]
    pub unsafe fn shl_trace_new_node(this: *mut Self, tag: *const TraceNewNode) -> *mut Self {
        print_trace_color(
            print_print_node(
                print_str(
                    print_print_node_label(
                        print_str(
                            ostream::shl_void(
                                print_str(
                                    print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::DarkGreen),
                                    c"+ ".as_ptr(),
                                ),
                                (*tag).node as *const rt::c_void,
                            ),
                            c"  ".as_ptr(),
                        ),
                        &PrintNodeLabel::new((*tag).node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new((*tag).node as *const NodeBase, false, false),
            ),
            TraceColor::Reset,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_new_control_node(this: *mut Self, tag: *const TraceNewControlNode) -> *mut Self {
        let has_regalloc_data = false;
        let skip_targets = true;
        print_trace_color(
            print_print_node(
                print_str(
                    print_print_node_label(
                        print_str(
                            ostream::shl_void(
                                print_str(
                                    print_trace_color(&raw mut (*this).os as *mut ostream, TraceColor::DarkGreen),
                                    c"+ ".as_ptr(),
                                ),
                                (*tag).node as *const rt::c_void,
                            ),
                            c"  ".as_ptr(),
                        ),
                        &PrintNodeLabel::new((*tag).node as *const NodeBase),
                    ),
                    c": ".as_ptr(),
                ),
                &PrintNode::new((*tag).node as *const NodeBase, has_regalloc_data, skip_targets),
            ),
            TraceColor::Reset,
        );
        this
    }

    #[inline]
    pub unsafe fn shl_trace_virtual_objects(this: *mut Self, tag: *const TraceVirtualObjects) -> *mut Self {
        let mut begin = (*(*tag).virtual_objects).begin();
        let end = (*(*tag).virtual_objects).end();
        while begin.ne(end) {
            let vo = *VirtualObjectListIterator::deref(&raw mut begin) as *const VirtualObject;
            MaglevGraphLabeller::print_node_label(
                get_current_graph_labeller(),
                &raw mut (*this).os as *mut ostream,
                vo as *const NodeBase,
                false,
            );
            print_str(&raw mut (*this).os as *mut ostream, c"; ".as_ptr());
            VirtualObjectListIterator::inc(&raw mut begin);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_trace_ident(this: *mut Self, tag: TraceIdent) -> *mut Self {
        print_str(&raw mut (*this).os as *mut ostream, c"          ".as_ptr());
        this
    }

    #[inline]
    pub unsafe fn shl_trace_newline(this: *mut Self, tag: TraceNewline) -> *mut Self {
        print_string(
            print_str(&raw mut (*this).os as *mut ostream, c"\n".as_ptr()),
            &raw const (*(*this).tracer).cached_prefix,
        );
        this
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for TraceLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceLogger) { TraceLogger::destroy(this) }
}

pub trait PrintIomT5<T, _CharT, _Traits>: Sized {
    unsafe fn print___iom_t5(__os: *mut ostream, __x: T) -> *mut ostream;
}
