// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-tracer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_i8_af5f};
use crate::lib::iomanip::{__iom_t5, __iom_t6, op_shl___iom_t5_ref, op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{ios_base, left};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::compiler::heap_refs::{ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph_labeller::{
    GetCurrentGraphLabeller, MaglevGraphLabeller, PrintNode, PrintNodeLabel, op_shl_PrintNodeLabel_ref,
};
use crate::src::maglev::maglev_ir::{
    ControlNode, Node, NodeBase, Opcode, PropertyKey, VirtualObject, VirtualObjectList, VirtualObjectList_Iterator_,
    op_shl_Opcode, op_shl_PropertyKey,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::objects::op_shl_Tagged_Object;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_Inlineability};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::ostreams::StdoutStream;
use rt::offset_of;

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

/// Trace graph building helpers.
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

/// Trace inlining helpers.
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tracer {
    pub info_: *const MaglevCompilationInfo,
    pub cached_prefix_: basic_string<i8>,
}

impl rt::Destroy for Tracer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Tracer) { Tracer::dtor(this) }
}

impl Tracer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).info_ = (*p1).info_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).cached_prefix_, &raw mut (*p1).cached_prefix_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).cached_prefix_); }

    #[inline]
    pub unsafe fn ctor_MaglevCompilationInfo_ptr(this: *mut Self, info: *const MaglevCompilationInfo) {
        (*this).info_ = info;
        <basic_string<i8>>::ctor(&raw mut (*this).cached_prefix_);
        rt::local!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        if (*v8_flags.p()).trace_with_compilation_id.to_bool() {
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u16(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                trace_color::kGray,
                            ),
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
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), ss);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).cached_prefix_, t_1.live());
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
    /// StdoutStream holds a recursive mutex for its lifetime, which serializes
    /// output from concurrent compilation threads (e.g. turbolev) so that a
    /// full TRACE block is emitted atomically.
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
    pub unsafe fn op_shl_i8_array_ref<const N: usize>(this: *mut Self, value: *const [i8; N]) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(&raw mut (*this).os_ as *mut ostream, value as *const i8);
        this
    }

    #[inline]
    pub unsafe fn op_shl_T<T: Copy>(this: *mut Self, value: *mut T) -> *mut Self {
        ostream::op_shl_void_ptr(&raw mut (*this).os_ as *mut ostream, value as *const rt::c_void);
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
        op_shl___iom_t5_ref(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl___iom_t6(this: *mut Self, value: __iom_t6) -> *mut Self {
        op_shl_i8_char_traits_i8(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_fn(this: *mut Self, value: Option<unsafe fn(*mut ios_base) -> *mut ios_base>) -> *mut Self {
        ostream::__Cr_op_shl_fn_912af(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, value: *const basic_string<i8>) -> *mut Self {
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
    pub unsafe fn op_shl_Handle_SharedFunctionInfo(this: *mut Self, value: Handle<SharedFunctionInfo>) -> *mut Self {
        crate::src::handles::handles::op_shl::<SharedFunctionInfo>(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Inlineability(this: *mut Self, value: SharedFunctionInfo_Inlineability) -> *mut Self {
        crate::src::objects::shared_function_info::op_shl(&raw mut (*this).os_ as *mut ostream, value);
        this
    }

    #[inline]
    pub unsafe fn op_shl_Tagged_SharedFunctionInfo(
        this: *mut Self,
        value: internal_Tagged_c3d49<SharedFunctionInfo>,
    ) -> *mut Self {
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
    pub unsafe fn op_shl_TracePush_ref(this: *mut Self, tag: *const TracePush) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_i8_af5f(
                    op_shl_i8_char_traits_i8(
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
                        SharedFunctionInfoRef::object(&raw const (*tag).shared)
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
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
                    op_shl_i8_char_traits_i8(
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
                        SharedFunctionInfoRef::object(&raw const (*tag).shared)
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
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
                    op_shl_i8_char_traits_i8(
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
                        SharedFunctionInfoRef::object(&raw const (*tag).shared)
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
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
                    op_shl_i8_char_traits_i8(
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
                        SharedFunctionInfoRef::object(&raw const (*tag).shared)
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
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
                    op_shl_i8_char_traits_i8(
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
                        SharedFunctionInfoRef::object(&raw const (*tag).shared)
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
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
        let kHasRegallocData = false;
        let kSkipTargets = true;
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
        let mut begin_1 = (*(*tag).virtual_objects).begin();
        let end_1 = (*(*tag).virtual_objects).end();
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
