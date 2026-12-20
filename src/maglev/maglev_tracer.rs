// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::iomanip::{__iom_t5, __iom_t6, setw};
use crate::lib::ios::{ios_base, left};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::compiler::heap_refs::{ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::copies::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_i8_af5f};
use crate::src::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{Handle_SharedFunctionInfo, op_shl_SharedFunctionInfo};
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::{
    GetCurrentGraphLabeller, MaglevGraphLabeller, PrintNode, PrintNodeLabel, op_shl_PrintNodeLabel_ref,
};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    ControlNode, Node, NodeBase, Opcode, Phi, PropertyKey, VirtualObject, VirtualObjectList,
    VirtualObjectList_Iterator_, op_shl_Opcode, op_shl_PropertyKey,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::objects::tagged::{Tagged_Object, Tagged_SharedFunctionInfo};
use crate::src::utils::ostreams::StdoutStream;

pub type TraceColor = u8;
pub mod trace_color {
    pub const kWhite: u8 = 97;
    pub const kReset: u8 = 0;
    pub const kGray: u8 = 90;
    pub const kRed: u8 = 91;
    pub const kGreen: u8 = 92;
    pub const kYellow: u8 = 93;
    pub const kBlue: u8 = 94;
    pub const kMagenta: u8 = 95;
    pub const kCyan: u8 = 96;
    pub const kDarkGray: u8 = 30;
    pub const kDarkRed: u8 = 31;
    pub const kDarkGreen: u8 = 32;
    pub const kDarkYellow: u8 = 33;
    pub const kDarkBlue: u8 = 34;
    pub const kDarkMagenta: u8 = 35;
    pub const kDarkCyan: u8 = 36;
    pub const kLightGray: u8 = 37;
    pub const kBold: u8 = 1;
    pub const kDim: u8 = 2;
    pub const kInfo: u8 = kLightGray;
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, color: TraceColor) -> *mut ostream {
    if (*v8_flags.p()).log_colour.to_bool() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"\x1b[".as_ptr()), color as i32),
            c"m".as_ptr(),
        );
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceBytecode {
    pub iterator: *mut BytecodeArrayIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceVirtualObjects {
    pub virtual_objects: *const VirtualObjectList,
}

// Trace graph building helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewNode {
    pub node: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceNewControlNode {
    pub node: *mut ControlNode,
}

// Trace inlining helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracePush {
    pub shared: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTry {
    pub shared: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceSkip {
    pub shared: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInlineEager {
    pub shared: SharedFunctionInfoRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInline {
    pub shared: SharedFunctionInfoRef,
}

// Random helpers.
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracer {
    pub info_: *const MaglevCompilationInfo,
    pub cached_prefix_: string,
}

impl rt::Destroy for Tracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Tracer) { Tracer::dtor(this) }
}

impl Tracer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).info_ = (*p1).info_;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).cached_prefix_, &raw mut (*p1).cached_prefix_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).cached_prefix_); }

    #[inline]
    pub unsafe fn ctor_MaglevCompilationInfo_ptr(this: *mut Self, info: *const MaglevCompilationInfo) {
        (*this).info_ = info;
        string::ctor(&raw mut (*this).cached_prefix_);
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        if (*v8_flags.p()).trace_with_compilation_id.to_bool() {
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u16(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl((ss as *mut u8).add(16) as *mut ostream, trace_color::kGray),
                            if MaglevCompilationInfo::is_turbolev(info) { c"[TLV:".as_ptr() } else { c"[ML:".as_ptr() },
                        ),
                        MaglevCompilationInfo::trace_id(info),
                    ),
                    c"] ".as_ptr(),
                ),
                trace_color::kReset,
            );
        }
        {
            rt::temp!(t_1, string);
            stringstream::str__const(t_1.p(), ss);
            string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).cached_prefix_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *const MaglevCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn IsEnabled(this: *const Self) -> bool { MaglevCompilationInfo::is_tracing_enabled((*this).info_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceLogger {
    pub tracer_: *const Tracer,
    // StdoutStream holds a recursive mutex for its lifetime, which serializes
    // output from concurrent compilation threads (e.g. turbolev) so that a
    // full TRACE block is emitted atomically.
    pub os_: StdoutStream,
}

impl rt::Destroy for TraceLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceLogger) { TraceLogger::dtor(this) }
}

impl TraceLogger {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, tracer: *const Tracer) {
        (*this).tracer_ = tracer;
        StdoutStream::ctor(&raw mut (*this).os_);
        op_shl_i8_char_traits_i8_allocator_i8(
            &raw mut (*this).os_ as *mut ostream,
            &raw const (*tracer).cached_prefix_,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kReset),
            Some(endl_i8_char_traits_i8),
        );
        StdoutStream::dtor(&raw mut (*this).os_);
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_45071(this: *mut Self, value: *const [i8; 10]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_df0ee(this: *mut Self, value: *const [i8; 11]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_6eb97(this: *mut Self, value: *const [i8; 12]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_b0744(this: *mut Self, value: *const [i8; 13]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_28aa8(this: *mut Self, value: *const [i8; 14]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_36c18(this: *mut Self, value: *const [i8; 15]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_e5e97(this: *mut Self, value: *const [i8; 16]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_fcb77(this: *mut Self, value: *const [i8; 17]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_68bfa(this: *mut Self, value: *const [i8; 18]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_edcc3(this: *mut Self, value: *const [i8; 19]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_9a296(this: *mut Self, value: *const [i8; 20]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_6c43c(this: *mut Self, value: *const [i8; 21]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_cb9da(this: *mut Self, value: *const [i8; 22]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_49acb(this: *mut Self, value: *const [i8; 23]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_6aff1(this: *mut Self, value: *const [i8; 24]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_e841c(this: *mut Self, value: *const [i8; 25]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_bcb58(this: *mut Self, value: *const [i8; 26]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_8e723(this: *mut Self, value: *const [i8; 27]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_f32d2(this: *mut Self, value: *const [i8; 28]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_a73bc(this: *mut Self, value: *const [i8; 29]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_4c2ea(this: *mut Self, value: *const [i8; 2]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_a3353(this: *mut Self, value: *const [i8; 30]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_d34fe(this: *mut Self, value: *const [i8; 31]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_b1d1c(this: *mut Self, value: *const [i8; 32]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_aa899(this: *mut Self, value: *const [i8; 33]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_20acb(this: *mut Self, value: *const [i8; 34]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_b8b65(this: *mut Self, value: *const [i8; 35]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_049eb(this: *mut Self, value: *const [i8; 36]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_e69ca(this: *mut Self, value: *const [i8; 37]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_3ec6d(this: *mut Self, value: *const [i8; 38]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_2d4be(this: *mut Self, value: *const [i8; 39]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_34f55(this: *mut Self, value: *const [i8; 3]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_688e4(this: *mut Self, value: *const [i8; 40]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_c6f7c(this: *mut Self, value: *const [i8; 41]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_ce7c8(this: *mut Self, value: *const [i8; 42]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_f3128(this: *mut Self, value: *const [i8; 43]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_fdc50(this: *mut Self, value: *const [i8; 44]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_d1ef4(this: *mut Self, value: *const [i8; 45]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_2f686(this: *mut Self, value: *const [i8; 46]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_840f6(this: *mut Self, value: *const [i8; 47]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_a8634(this: *mut Self, value: *const [i8; 49]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_7255b(this: *mut Self, value: *const [i8; 4]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_fb935(this: *mut Self, value: *const [i8; 50]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_7eef6(this: *mut Self, value: *const [i8; 51]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_edceb(this: *mut Self, value: *const [i8; 52]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_f546a(this: *mut Self, value: *const [i8; 54]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_7db11(this: *mut Self, value: *const [i8; 55]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_2aa48(this: *mut Self, value: *const [i8; 56]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_80459(this: *mut Self, value: *const [i8; 57]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_e81e1(this: *mut Self, value: *const [i8; 58]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_43221(this: *mut Self, value: *const [i8; 59]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_99585(this: *mut Self, value: *const [i8; 5]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_fd6eb(this: *mut Self, value: *const [i8; 60]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_a4842(this: *mut Self, value: *const [i8; 61]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_2107d(this: *mut Self, value: *const [i8; 62]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_3255a(this: *mut Self, value: *const [i8; 63]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_34846(this: *mut Self, value: *const [i8; 64]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_9d4aa(this: *mut Self, value: *const [i8; 65]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_4cc07(this: *mut Self, value: *const [i8; 66]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_af93b(this: *mut Self, value: *const [i8; 67]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_5830c(this: *mut Self, value: *const [i8; 68]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_12d0b(this: *mut Self, value: *const [i8; 6]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_b825a(this: *mut Self, value: *const [i8; 70]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_ac61b(this: *mut Self, value: *const [i8; 71]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_cb60f(this: *mut Self, value: *const [i8; 72]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_5090c(this: *mut Self, value: *const [i8; 74]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_cf52a(this: *mut Self, value: *const [i8; 76]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_4fc56(this: *mut Self, value: *const [i8; 79]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_a01b7(this: *mut Self, value: *const [i8; 7]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_3c480(this: *mut Self, value: *const [i8; 82]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_db385(this: *mut Self, value: *const [i8; 86]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_209b1(this: *mut Self, value: *const [i8; 8]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_3da00(this: *mut Self, value: *const [i8; 95]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn maglev_op_shl_i8_array_i8_array_ref_118_50844(this: *mut Self, value: *const [i8; 9]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, value: *const i8) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_f64(this: *mut Self, value: f64) -> *mut Self {
        ostream::op_shl_f64(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_f32(this: *mut Self, value: f32) -> *mut Self {
        ostream::op_shl_f32(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_i32(this: *mut Self, value: i32) -> *mut Self {
        ostream::op_shl_i32(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl___iom_t5(this: *mut Self, value: __iom_t5) -> *mut Self {
        op_shl_i8_char_traits_i8(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl___iom_t6(this: *mut Self, value: __iom_t6) -> *mut Self {
        crate::lib::iomanip::op_shl_i8_char_traits_i8(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_fn(this: *mut Self, value: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> *mut Self {
        ostream::__Cr_op_shl_fn_912af(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, value: *const string) -> *mut Self {
        op_shl_i8_char_traits_i8_allocator_i8(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_u32(this: *mut Self, value: u32) -> *mut Self {
        ostream::op_shl_u32(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, value: usize) -> *mut Self {
        ostream::op_shl_usize(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Handle_SharedFunctionInfo(this: *mut Self, value: Handle_SharedFunctionInfo) -> *mut Self {
        op_shl_SharedFunctionInfo(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Inlineability(this: *mut Self, value: SharedFunctionInfo_Inlineability) -> *mut Self {
        crate::src::objects::shared_function_info::op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Tagged_SharedFunctionInfo(this: *mut Self, value: Tagged_SharedFunctionInfo) -> *mut Self {
        op_shl_Tagged_Object(
            &raw mut (*this).os_ as *mut ostream,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_ScopeInfoRef(this: *mut Self, value: ScopeInfoRef) -> *mut Self {
        crate::src::compiler::heap_refs::op_shl(&raw mut (*this).os_ as *mut ostream, value.base.base);
        this
    }

    #[inline]
    pub unsafe fn op_shl_KnownNodeAspects(this: *mut Self, value: *const KnownNodeAspects) -> *mut Self {
        crate::src::maglev::maglev_known_node_aspects::op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_a0d7(this: *mut Self, value: *mut MergePointInterpreterFrameState) -> *mut Self {
        ostream::op_shl_void_ptr(&raw mut (*this).os_ as *mut ostream, value as *const rt::c_void);
        this
    }

    #[inline]
    pub unsafe fn op_shl_NodeType(this: *mut Self, value: *const NodeType) -> *mut Self {
        crate::src::maglev::maglev_node_type::op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Opcode(this: *mut Self, value: Opcode) -> *mut Self {
        op_shl_Opcode(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Phi_ptr(this: *mut Self, value: *mut Phi) -> *mut Self {
        ostream::op_shl_void_ptr(&raw mut (*this).os_ as *mut ostream, value as *const rt::c_void);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintNode(this: *mut Self, value: *const PrintNode) -> *mut Self {
        crate::src::maglev::maglev_graph_labeller::op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PrintNodeLabel(this: *mut Self, value: *const PrintNodeLabel) -> *mut Self {
        op_shl_PrintNodeLabel_ref(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_PropertyKey(this: *mut Self, value: PropertyKey) -> *mut Self {
        op_shl_PropertyKey(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceColor(this: *mut Self, value: TraceColor) -> *mut Self {
        op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_VirtualObject_ptr(this: *mut Self, value: *mut VirtualObject) -> *mut Self {
        ostream::op_shl_void_ptr(&raw mut (*this).os_ as *mut ostream, value as *const rt::c_void);
        this
    }

    #[inline]
    pub unsafe fn op_shl_TracePush_ref(this: *mut Self, tag: *const TracePush) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    crate::lib::iomanip::op_shl_i8_char_traits_i8(
                        op_shl(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kYellow),
                                        c"➕ PUSH   ".as_ptr(),
                                    ),
                                    trace_color::kReset,
                                ),
                                Some(left),
                            ),
                            trace_color::kCyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).op_arrow().op_arrow(),
                    ))
                    .0,
                ),
                trace_color::kReset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl(this: *mut Self, tag: *const TraceTry) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    crate::lib::iomanip::op_shl_i8_char_traits_i8(
                        op_shl(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kYellow),
                                        c"🔍 TRY    ".as_ptr(),
                                    ),
                                    trace_color::kReset,
                                ),
                                Some(left),
                            ),
                            trace_color::kCyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).op_arrow().op_arrow(),
                    ))
                    .0,
                ),
                trace_color::kReset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceSkip_ref(this: *mut Self, tag: *const TraceSkip) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    crate::lib::iomanip::op_shl_i8_char_traits_i8(
                        op_shl(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kRed),
                                        c"❌ SKIP   ".as_ptr(),
                                    ),
                                    trace_color::kReset,
                                ),
                                Some(left),
                            ),
                            trace_color::kCyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).op_arrow().op_arrow(),
                    ))
                    .0,
                ),
                trace_color::kReset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceInlineEager_ref(this: *mut Self, tag: *const TraceInlineEager) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    crate::lib::iomanip::op_shl_i8_char_traits_i8(
                        op_shl(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kGreen),
                                        c"⚡ INLINE ".as_ptr(),
                                    ),
                                    trace_color::kReset,
                                ),
                                Some(left),
                            ),
                            trace_color::kCyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).op_arrow().op_arrow(),
                    ))
                    .0,
                ),
                trace_color::kReset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceInline_ref(this: *mut Self, tag: *const TraceInline) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    crate::lib::iomanip::op_shl_i8_char_traits_i8(
                        op_shl(
                            ostream::__Cr_op_shl_fn_912af(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kGreen),
                                        c"✅ INLINE ".as_ptr(),
                                    ),
                                    trace_color::kReset,
                                ),
                                Some(left),
                            ),
                            trace_color::kCyan,
                        ),
                        setw(30),
                    ),
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        SharedFunctionInfoRef::object(&raw const (*tag).shared).op_arrow().op_arrow(),
                    ))
                    .0,
                ),
                trace_color::kReset,
            ),
            c" ".as_ptr(),
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceBytecode_ref(this: *mut Self, bytecode: *const TraceBytecode) -> *mut Self {
        BytecodeArrayIterator::PrintCurrentBytecodeTo((*bytecode).iterator, &raw mut (*this).os_ as *mut ostream);
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceNewNode_ref(this: *mut Self, tag: *const TraceNewNode) -> *mut Self {
        op_shl(
            crate::src::maglev::maglev_graph_labeller::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kDarkGreen),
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
            trace_color::kReset,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceNewControlNode_ref(this: *mut Self, tag: *const TraceNewControlNode) -> *mut Self {
        let kHasRegallocData: bool = false;
        let kSkipTargets: bool = true;
        op_shl(
            crate::src::maglev::maglev_graph_labeller::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintNodeLabel_ref(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(&raw mut (*this).os_ as *mut ostream, trace_color::kDarkGreen),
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
                &PrintNode::new((*tag).node as *const NodeBase, kHasRegallocData, kSkipTargets),
            ),
            trace_color::kReset,
        );
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceVirtualObjects_ref(this: *mut Self, tag: *const TraceVirtualObjects) -> *mut Self {
        let range_1: *const VirtualObjectList = (*tag).virtual_objects;
        let mut begin_1: VirtualObjectList_Iterator_ = (*range_1).begin();
        let end_1: VirtualObjectList_Iterator_ = (*range_1).end();
        while begin_1.op_ne(end_1) {
            let vo = *VirtualObjectList_Iterator_::op_deref(&raw mut begin_1) as *const VirtualObject;
            MaglevGraphLabeller::PrintNodeLabel(
                GetCurrentGraphLabeller(),
                &raw mut (*this).os_ as *mut ostream,
                vo as *const NodeBase,
                false,
            );
            op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, c"; ".as_ptr());
            VirtualObjectList_Iterator_::op_inc(&raw mut begin_1);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceIdent_ref(this: *mut Self, tag: TraceIdent) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, c"          ".as_ptr());
        this
    }

    #[inline]
    pub unsafe fn op_shl_TraceNewline_ref(this: *mut Self, tag: TraceNewline) -> *mut Self {
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, c"\n".as_ptr()),
            &raw const (*(*this).tracer_).cached_prefix_,
        );
        this
    }
}
