// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::left_plain;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::src::base::string_format;
use crate::src::base::logging::Shl;
use crate::src::compiler::operator;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
#[cfg(feature = "v8")]
use crate::src::copies::lib::ostream::{endl_plain, print_i8};
#[cfg(feature = "v8")]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_labeller::{
    PrintNode, PrintNodeLabel, get_current_graph_labeller, print_print_node, print_print_node_label,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{ControlNode, Node, VirtualObjectList};
#[cfg(feature = "v8")]
use crate::src::utils::ostreams::StdoutStream;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn print_trace_color(os: Ptr<ostream>, color: TraceColor) -> Ptr<ostream> {
    if V8_FLAGS.log_colour.to_value() {
        print_str(print_str(os, c"\x1b[".p()).shl_i32(color as i32), c"m".p());
    }
    os
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ostream> as operator::OpShl<TraceColor>: op_shl(os: Self, color: TraceColor) -> Self = print_trace_color);

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBytecode {
    pub iterator: Ptr<BytecodeArrayIterator>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceVirtualObjects {
    pub virtual_objects: Ptr<VirtualObjectList>,
}

/// Trace graph building helpers.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewNode {
    pub node: Ptr<Node>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewControlNode {
    pub node: Ptr<ControlNode>,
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

/// There is a Tracer for each function that is inlined, also when nothing is
/// traced. So it does nothing until something is printed.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracer {
    pub info: Ptr<MaglevCompilationInfo>,
}

#[cfg(feature = "v8")]
impl Tracer {
    #[inline]
    pub unsafe fn new(info: Ptr<MaglevCompilationInfo>) -> Self { Self { info } }

    #[inline]
    pub unsafe fn info(self) -> Ptr<MaglevCompilationInfo> { self.info }

    #[inline]
    pub unsafe fn is_enabled(self) -> bool { self.info.is_tracing_enabled() }

    #[inline]
    pub unsafe fn print_prefix(&self, os: Ptr<ostream>) {
        if !V8_FLAGS.trace_with_compilation_id.to_value() {
            return;
        }
        print_trace_color(
            print_str(
                print_str(
                    print_trace_color(os, TraceColor::Gray),
                    if self.info.is_turbolev() { c"[TLV:".p() } else { c"[ML:".p() },
                )
                .shl_u16(self.info.trace_id()),
                c"] ".p(),
            ),
            TraceColor::Reset,
        );
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceLogger {
    pub tracer: Tracer,
    /// StdoutStream holds a recursive mutex for its lifetime, which serializes
    /// output from concurrent compilation threads (e.g. turbolev) so that a
    /// full TRACE block is emitted atomically.
    pub os: StdoutStream,
}

#[cfg(feature = "v8")]
impl TraceLogger {
    #[inline]
    pub unsafe fn construct(&self, tracer: Tracer) {
        self.m().tracer = tracer;
        self.os.construct();
        self.tracer.print_prefix(self.os.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        print_trace_color(self.os.p().cast(), TraceColor::Reset).shl(Some(endl_plain));
        self.os.destroy();
    }

    #[inline]
    pub unsafe fn shl_i8<const N: usize>(&self, value: Ptr<[i8; N]>) -> Ptr<Self> {
        print_str(self.os.p().cast(), value.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy, U: Copy>(&self, value: T) -> Ptr<Self>
    where
        Ptr<ostream>: string_format::OpShl<T, U>,
    {
        <Ptr<ostream> as string_format::OpShl<T, U>>::op_shl(self.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(&self, value: T) -> Ptr<Self>
    where
        ostream: Shl<T>,
    {
        <ostream as Shl<T>>::shl(&self.os.p().cast::<ostream>(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_4<T: Copy>(&self, value: T) -> Ptr<Self>
    where
        Ptr<ostream>: OpShl<T, i8, CharTraitsI8>,
    {
        <Ptr<ostream> as OpShl<T, i8, CharTraitsI8>>::op_shl(self.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(&self, value: T) -> Ptr<Self>
    where
        Ptr<ostream>: operator::OpShl<T>,
    {
        <Ptr<ostream> as operator::OpShl<T>>::op_shl(self.os.p().cast(), value);
        self.p()
    }

    #[inline]
    pub unsafe fn shl_ptr<T: Copy>(&self, value: Ptr<T>) -> Ptr<Self> {
        self.os.p().cast::<ostream>().shl_void(value.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_push(&self, tag: Ptr<TracePush>) -> Ptr<Self> {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            print_trace_color(
                                print_str(print_trace_color(self.os.p().cast(), TraceColor::Yellow), c"➕ PUSH   ".p()),
                                TraceColor::Reset,
                            )
                            .shl_2(Some(left_plain)),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(tag.shared.object().debug_name_c_str()).0,
                ),
                TraceColor::Reset,
            ),
            c" ".p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_try(&self, tag: Ptr<TraceTry>) -> Ptr<Self> {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            print_trace_color(
                                print_str(print_trace_color(self.os.p().cast(), TraceColor::Yellow), c"🔍 TRY    ".p()),
                                TraceColor::Reset,
                            )
                            .shl_2(Some(left_plain)),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(tag.shared.object().debug_name_c_str()).0,
                ),
                TraceColor::Reset,
            ),
            c" ".p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_skip(&self, tag: Ptr<TraceSkip>) -> Ptr<Self> {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            print_trace_color(
                                print_str(print_trace_color(self.os.p().cast(), TraceColor::Red), c"❌ SKIP   ".p()),
                                TraceColor::Reset,
                            )
                            .shl_2(Some(left_plain)),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(tag.shared.object().debug_name_c_str()).0,
                ),
                TraceColor::Reset,
            ),
            c" ".p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_inline_eager(&self, tag: Ptr<TraceInlineEager>) -> Ptr<Self> {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            print_trace_color(
                                print_str(print_trace_color(self.os.p().cast(), TraceColor::Green), c"⚡ INLINE ".p()),
                                TraceColor::Reset,
                            )
                            .shl_2(Some(left_plain)),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(tag.shared.object().debug_name_c_str()).0,
                ),
                TraceColor::Reset,
            ),
            c" ".p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_inline(&self, tag: Ptr<TraceInline>) -> Ptr<Self> {
        print_str(
            print_trace_color(
                print_i8(
                    print___iom_t6(
                        print_trace_color(
                            print_trace_color(
                                print_str(print_trace_color(self.os.p().cast(), TraceColor::Green), c"✅ INLINE ".p()),
                                TraceColor::Reset,
                            )
                            .shl_2(Some(left_plain)),
                            TraceColor::Cyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(tag.shared.object().debug_name_c_str()).0,
                ),
                TraceColor::Reset,
            ),
            c" ".p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_bytecode(&self, bytecode: Ptr<TraceBytecode>) -> Ptr<Self> {
        bytecode.iterator.print_current_bytecode_to(self.os.p().cast());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_new_node(&self, tag: Ptr<TraceNewNode>) -> Ptr<Self> {
        print_trace_color(
            print_print_node(
                print_str(
                    print_print_node_label(
                        print_str(
                            print_str(print_trace_color(self.os.p().cast(), TraceColor::DarkGreen), c"+ ".p())
                                .shl_void(tag.node.cast()),
                            c"  ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(tag.node.cast())),
                    ),
                    c": ".p(),
                ),
                Ptr::to(&mut PrintNode::new(tag.node.cast(), false, false)),
            ),
            TraceColor::Reset,
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_new_control_node(&self, tag: Ptr<TraceNewControlNode>) -> Ptr<Self> {
        let has_regalloc_data = false;
        let skip_targets = true;
        print_trace_color(
            print_print_node(
                print_str(
                    print_print_node_label(
                        print_str(
                            print_str(print_trace_color(self.os.p().cast(), TraceColor::DarkGreen), c"+ ".p())
                                .shl_void(tag.node.cast()),
                            c"  ".p(),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(tag.node.cast())),
                    ),
                    c": ".p(),
                ),
                Ptr::to(&mut PrintNode::new(tag.node.cast(), has_regalloc_data, skip_targets)),
            ),
            TraceColor::Reset,
        );
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_virtual_objects(&self, tag: Ptr<TraceVirtualObjects>) -> Ptr<Self> {
        let begin = tag.virtual_objects.begin();
        let end = tag.virtual_objects.end();
        while begin.ne(end) {
            let vo = *begin.deref();
            get_current_graph_labeller().print_node_label(self.os.p().cast(), vo.cast(), false);
            print_str(self.os.p().cast(), c"; ".p());
            begin.inc();
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_ident(&self, tag: TraceIdent) -> Ptr<Self> {
        print_str(self.os.p().cast(), c"          ".p());
        self.p()
    }

    #[inline]
    pub unsafe fn shl_trace_newline(&self, tag: TraceNewline) -> Ptr<Self> {
        print_str(self.os.p().cast(), c"\n".p());
        self.tracer.print_prefix(self.os.p().cast());
        self.p()
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for TraceLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceLogger) { TraceLogger::destroy(&*this) }
}

pub trait OpShl<T, _CharT, _Traits>: Sized {
    unsafe fn op_shl(__os: Ptr<ostream>, __x: T) -> Ptr<ostream>;
}

// We assume that the class using this macro has a field tracer.
#[cfg(feature = "v8")]
macro_rules! trace_inlining {
    ($this:expr, $a:expr) => {
        if $this.tracer.info().flags().trace_inlining && $this.tracer.is_enabled() {
            rt::object!(
                crate::src::maglev::maglev_tracer::TraceLogger,
                t = crate::src::maglev::maglev_tracer::TraceLogger::construct($this.tracer)
            );
            t.shl_trace_skip($a);
        }
    };
}
#[cfg(feature = "v8")]
pub(crate) use trace_inlining;
