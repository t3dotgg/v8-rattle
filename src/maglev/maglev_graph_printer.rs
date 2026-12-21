// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-printer.cc, src/maglev/maglev-graph-printer.h

use std::ptr;
use crate::imports::cout;
use crate::lib::fstream::ofstream;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, print_i8, setfill, setw};
use crate::lib::ios::{IosVtable, ios, ios_base, ios_base_seekdir, streampos};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{OstreamVtable, ostream, print_str, print_string};
use crate::lib::set::{SetBasicBlock, SetUsizeAllocator};
use crate::lib::streambuf::{StreambufVtable, streambuf};
use crate::lib::string::string;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::vector::vector;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::base::pointer_with_payload::RegisterState;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::source_position::ne;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::compiler::backend::instruction::print_instruction_operand;
use crate::src::copies::lib::algorithm::replace;
use crate::src::copies::lib::math::log10;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::diagnostics::gdb_jit::get_maglev_graph_filename;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{
    MaglevGraphLabellerProvenance, PrintNode, PrintNodeLabel, get_current_graph_labeller, print_print_node,
    print_print_node_label,
};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{
    BigIntBinaryOperation, BranchControlNode, Call, CallBuiltin, CallForwardVarargs, CallKnownApiFunction,
    CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf, CallWithArrayLike, CallWithSpread,
    CheckDerivedConstructResult, ConstInput, Construct, ConstructForwardVarargs, ConstructWithSpread, ControlNode,
    CreateArrayLiteral, CreateFunctionContext, CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral,
    CreateShallowObjectLiteral, DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, DeoptFrame, DeoptInfo,
    FastCreateClosure, Field, FieldType, Float64ToString, ForEachSlotIterationMode, ForInNext, FrameType,
    FunctionEntryStackCheck, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor,
    GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual,
    GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate,
    GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract, GetIterator,
    GetKeyedGeneric, GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, InlinedAllocation,
    Int32ToString, JumpLoop, LazyDeoptInfo, LoadDictionaryField, LoadGlobal, LoadNamedFromSuperGeneric,
    LoadNamedGeneric, Node, NodeBase, NumberToString, ObjectIsArray, Opcode, Phi, ReduceInterruptBudgetForLoop,
    SetKeyedGeneric, SetNamedGeneric, SmiToString, StoreContextSlotWithWriteBarrier, StoreGlobal,
    StoreInArrayLiteralGeneric, StringConcat, StringEqual, StringLocaleCompareIntl, Switch, TestInstanceOf, Throw,
    ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToName, ToNumberOrNumeric, ToObject, ToString, UnconditionalControlNode, ValueNode,
    ValueRepresentation, VirtualObject, is_dead,
};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_regalloc_data::{RegisterMerge, load_merge_state_value_node};
use crate::src::maglev::maglev_regalloc_node_info::{INVALID_NODE_ID, InputLocation};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::print_object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::utils::print_bytecode_offset;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitor {
    pub os: Ptr<ostream>,
    pub counting_stream: Ptr<LineCountingStream>,
    pub os_for_additional_info: unique_ptr<ostream, default_delete<ostream>>,
    pub loop_headers: SetBasicBlock,
    pub targets: vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>,
    pub max_node_id: u32,
    pub existing_provenance: MaglevGraphLabellerProvenance,
    pub phase: MaglevPhase,
    pub is_maglev: bool,
}

impl MaglevPrintingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.targets.destroy();
        self.loop_headers.destroy();
        self.os_for_additional_info.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn os(&self) -> Ptr<ostream> { self.os_for_additional_info.deref() }

    #[inline]
    pub unsafe fn has_regalloc_data(&self) -> bool {
        self.is_maglev && self.phase as i32 >= MaglevPhase::AnyUseMarking as i32
    }

    #[inline]
    pub unsafe fn print_sweepable_dead_phis(&self) -> bool {
        // The AnyUseMarking processor can keep phis in the graph but remove their
        // backedge, which leads to DCHECK failures when trying to print regalloc
        // data for the removed backedge when displaying phi gap moves. We thus use
        // the avoid printing regalloc data for dead phis' inputs after this phase.
        if !self.is_maglev {
            // Turbolev never has Maglev regalloc, so no issues there.
            return true;
        }
        // The regalloc data can be incomplete only after AnyUseMarking.
        !matches!(self.phase, MaglevPhase::AnyUseMarking)
    }
}

pub unsafe fn int_width(val: i32) -> i32 {
    if val == -1 {
        return 2;
    }
    rt::f64_to_i32(rt::math::ceil(log10(val.wrapping_add(1))))
}

pub unsafe fn max_id_width(max_node_id: u32, padding_adjustement: i32) -> i32 {
    let mut max_width = int_width(get_current_graph_labeller().max_node_id());
    if max_node_id != INVALID_NODE_ID {
        max_width = max_width.wrapping_add(int_width(max_node_id as i32).wrapping_add(1));
    }
    max_width.wrapping_add(2).wrapping_add(padding_adjustement)
}

pub unsafe fn print_padded_id(
    os: Ptr<ostream>,
    max_node_id: u32,
    has_regalloc_data: bool,
    node: Ptr<NodeBase>,
    padding: Ptr<string>,
    padding_adjustement: i32,
) {
    let id = get_current_graph_labeller().node_id(node);
    let id_width = int_width(id);
    let other_id_width: i32 =
        if has_regalloc_data && node.has_id() { 1i32.wrapping_add(int_width(node.id() as i32)) } else { 0 };
    let max_width = max_id_width(max_node_id, padding_adjustement);
    let padding_width = max_width.wrapping_sub(id_width).wrapping_sub(other_id_width).max(0);
    for _ in 0..padding_width {
        print_string(os, padding);
    }
    if V8_FLAGS.log_colour.to_value() {
        print_str(os, c"\x1b[0m".p());
    }
    if has_regalloc_data && node.has_id() {
        print_str(os.shl_u32(node.id()), c"/".p());
    }
    print_str(os.shl_i32(get_current_graph_labeller().node_id(node)), c": ".p());
}

pub unsafe fn print_padding(os: Ptr<ostream>, size: i32) {
    print_str(print___iom_t6(print_i8(os, setfill(b' ' as i8)), setw(size)), Ptr::new(rt::EMPTY.as_ptr()));
}

pub unsafe fn print_padding_u32(os: Ptr<ostream>, max_node_id: u32, padding_adjustement: i32) {
    print_padding(os, max_id_width(max_node_id, padding_adjustement));
}

pub type ConnectionLocation = u32;
pub const TOP: ConnectionLocation = 1 << 0;
pub const LEFT: ConnectionLocation = 1 << 1;
pub const RIGHT: ConnectionLocation = 1 << 2;
pub const BOTTOM: ConnectionLocation = 1 << 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Connection {
    pub connected: u8,
}

impl Connection {
    #[inline]
    pub unsafe fn new() -> Self { Self { connected: 0 } }

    #[inline]
    pub unsafe fn connect(&self, loc: ConnectionLocation) { self.m().connected |= loc as u8; }

    #[inline]
    pub unsafe fn add_horizontal(&self) {
        self.connect(LEFT);
        self.connect(RIGHT);
    }

    #[inline]
    pub unsafe fn add_vertical(&self) {
        self.connect(TOP);
        self.connect(BOTTOM);
    }

    #[inline]
    pub unsafe fn to_string(self) -> Ptr<i8> {
        match self.connected as ConnectionLocation {
            0 => return c" ".p(),
            TOP => return c"╵".p(),
            LEFT => return c"╴".p(),
            RIGHT => return c"╶".p(),
            BOTTOM => return c"╷".p(),
            3 => return c"╯".p(),
            5 => return c"╰".p(),
            10 => return c"╮".p(),
            12 => return c"╭".p(),
            9 => return c"│".p(),
            6 => return c"─".p(),
            11 => return c"┤".p(),
            13 => return c"├".p(),
            7 => return c"┴".p(),
            14 => return c"┬".p(),
            15 => return c"┼".p(),
            _ => {}
        }
        unreachable!()
    }
}

pub unsafe fn print_connection(os: Ptr<ostream>, c: Connection) -> Ptr<ostream> { print_str(os, c.to_string()) }

/// Print the vertical parts of connection arrows, optionally connecting arrows
/// that were only first created on this line (passed in "arrows_starting_here")
/// and should therefore connect rightwards instead of upwards.
pub unsafe fn print_vertical_arrows(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    arrows_starting_here: Ptr<SetUsizeAllocator>,
    targets_starting_here: Ptr<SetBasicBlock>,
    is_loop: bool,
) {
    let mut saw_start = false;
    let mut line_color: i32 = -1;
    let mut current_color: i32 = -1;
    let mut i: usize = 0;
    while i < targets.size() {
        let mut desired_color = line_color;
        let c = Connection::new();
        if saw_start {
            c.add_horizontal();
        }
        if ne_tree_const_iterator(arrows_starting_here.find_mut(i.p()), arrows_starting_here.end_mut())
            || ne_tree_const_iterator(targets_starting_here.find_mut(targets.index(i)), targets_starting_here.end_mut())
        {
            desired_color = (i % 6 + 1) as i32;
            line_color = desired_color;
            c.connect(RIGHT);
            c.connect(if is_loop { TOP } else { BOTTOM });
            saw_start = true;
        }
        // Only add the vertical connection if there was no other connection.
        if c.connected == 0 && !(*targets.index(i)).is_null() {
            desired_color = (i % 6 + 1) as i32;
            c.add_vertical();
        }
        if V8_FLAGS.log_colour.to_value() && desired_color != current_color && desired_color != -1 {
            print_str(print_str(os, c"\x1b[0;3".p()).shl_i32(desired_color), c"m".p());
            current_color = desired_color;
        }
        print_connection(os, c);
        i = i.wrapping_add(1);
    }
    // If there are no arrows starting here, clear the color. Otherwise,
    // print_padded_id will clear it.
    if V8_FLAGS.log_colour.to_value() && arrows_starting_here.empty() && targets_starting_here.empty() {
        print_str(os, c"\x1b[0m".p());
    }
}

/// Add a target to the target list in the first non-null position from the end.
/// This might have to extend the target list if there is no free spot.
pub unsafe fn add_target(
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    target: Ptr<BasicBlock>,
) -> usize {
    if targets.size() == 0 || !(*targets.back_mut()).is_null() {
        targets.push_back_copy(target);
        return targets.size().wrapping_sub(1);
    }
    let mut i = targets.size();
    while i > 0 {
        if !(*targets.index_mut(i - 1)).is_null() {
            break;
        }
        i -= 1;
    }
    *targets.index_mut(i).m() = target;
    i
}

/// If the target is not a fallthrough, add i to the target list in the first
/// non-null position from the end. This might have to extend the target list if
/// there is no free spot. Returns true if it was added, false if it was a
/// fallthrough.
pub unsafe fn add_target_if_not_next(
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    target: Ptr<BasicBlock>,
    next_block: Ptr<BasicBlock>,
    arrows_starting_here: Ptr<SetUsizeAllocator>,
) -> bool {
    if next_block == target {
        return false;
    }
    let index = add_target(targets, target);
    if !arrows_starting_here.is_null() {
        arrows_starting_here.insert_copy_2(index.p());
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstream {
    pub vptr: Ptr<rt::Table>,
    pub base_basic_streambuf: streambuf,
    pub os: Ptr<ostream>,
    pub targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    pub padding_size: i32,
    pub previous_was_new_line: bool,
    pub base_basic_ios: ios,
}

rt::derives!(MaglevPrintingVisitorOstream, base_basic_streambuf: streambuf);

impl MaglevPrintingVisitorOstream {
    #[inline]
    pub unsafe fn construct(
        &self,
        os: Ptr<ostream>,
        targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    ) {
        self.p().cast::<u8>().add(offset_of!(Self, base_basic_ios)).cast::<ios>().construct();
        self.construct_base(MAGLEV_PRINTING_VISITOR_OSTREAM_VTT.p().cast(), os, targets);
    }

    #[inline]
    pub unsafe fn construct_base(
        &self,
        vtt: Ptr<Ptr<rt::Table>>,
        os: Ptr<ostream>,
        targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    ) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().base_basic_streambuf.vptr = Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE, 1));
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.base_basic_streambuf.p());
        streambuf::construct(self);
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().base_basic_streambuf.vptr = Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE, 1));
        self.m().os = os;
        self.m().targets = targets;
        self.m().padding_size = 0;
        self.m().previous_was_new_line = true;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(MAGLEV_PRINTING_VISITOR_OSTREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_basic_ios)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        streambuf::destroy(self);
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn cast(os: unique_ptr<ostream, default_delete<ostream>>) -> Ptr<Self> { os.get().cast() }

    #[inline]
    pub unsafe fn set_padding(&self, padding_size: i32) { self.m().padding_size = padding_size; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub delete: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub overflow: unsafe fn(*mut MaglevPrintingVisitorOstream, i32) -> i32,
}

unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy(p0: *mut MaglevPrintingVisitorOstream) {
    (*p0).destroy()
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete(p0: *mut MaglevPrintingVisitorOstream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy_2(p0: *mut streambuf) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
        .cast::<MaglevPrintingVisitorOstream>()
        .destroy()
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete_2(p0: *mut streambuf) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
        .cast::<MaglevPrintingVisitorOstream>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8)
            .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
            .cast::<rt::c_void>(),
    );
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_imbue(p0: *mut streambuf, p1: *const locale) {
    (*p0).imbue(Ptr::new(p1))
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_setbuf(
    p0: *mut streambuf,
    p1: *mut i8,
    p2: isize,
) -> *mut streambuf {
    let p_ = (*p0).setbuf(Ptr::new(p1), p2);
    p_.raw()
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_seekoff(
    p0: *mut streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    (*p0).seekoff(p1, p2, p3)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_seekpos(
    p0: *mut streambuf,
    p1: streampos,
    p2: u32,
) -> streampos {
    (*p0).seekpos(p1, p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_sync(p0: *mut streambuf) -> i32 { (*p0).sync() }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_showmanyc(p0: *mut streambuf) -> isize { (*p0).showmanyc() }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_xsgetn(
    p0: *mut streambuf,
    p1: *mut i8,
    p2: isize,
) -> isize {
    (*p0).xsgetn(Ptr::new(p1), p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_underflow(p0: *mut streambuf) -> i32 { (*p0).underflow() }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_uflow(p0: *mut streambuf) -> i32 { (*p0).uflow() }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_pbackfail(p0: *mut streambuf, p1: i32) -> i32 {
    (*p0).pbackfail(p1)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_xsputn(
    p0: *mut streambuf,
    p1: *const i8,
    p2: isize,
) -> isize {
    (*p0).xsputn(Ptr::new(p1), p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_overflow(p0: *mut streambuf, p1: i32) -> i32 {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
        .cast::<MaglevPrintingVisitorOstream>()
        .overflow(p1)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy_3(p0: *mut ios) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios))
        .cast::<MaglevPrintingVisitorOstream>()
        .destroy()
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete_3(p0: *mut ios) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios))
        .cast::<MaglevPrintingVisitorOstream>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios)).cast::<rt::c_void>(),
    );
}
pub static MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE: rt::Const<(
    rt::VTableOf<MaglevPrintingVisitorOstreamVtable, 1>,
    rt::VTable<StreambufVtable>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(MaglevPrintingVisitorOstream, base_basic_ios) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MaglevPrintingVisitorOstreamVtable {
            destroy: maglev_printing_visitor_ostream_vtable_destroy,
            delete: maglev_printing_visitor_ostream_vtable_delete,
            overflow: |p0, p1| unsafe { (*p0).overflow(p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf) as isize),
        type_info: ptr::null(),
        slots: StreambufVtable {
            destroy: maglev_printing_visitor_ostream_vtable_destroy_2,
            delete: maglev_printing_visitor_ostream_vtable_delete_2,
            imbue: maglev_printing_visitor_ostream_vtable_imbue,
            setbuf: maglev_printing_visitor_ostream_vtable_setbuf,
            seekoff: maglev_printing_visitor_ostream_vtable_seekoff,
            seekpos: maglev_printing_visitor_ostream_vtable_seekpos,
            sync: maglev_printing_visitor_ostream_vtable_sync,
            showmanyc: maglev_printing_visitor_ostream_vtable_showmanyc,
            xsgetn: maglev_printing_visitor_ostream_vtable_xsgetn,
            underflow: maglev_printing_visitor_ostream_vtable_underflow,
            uflow: maglev_printing_visitor_ostream_vtable_uflow,
            pbackfail: maglev_printing_visitor_ostream_vtable_pbackfail,
            xsputn: maglev_printing_visitor_ostream_vtable_xsputn,
            overflow: maglev_printing_visitor_ostream_vtable_overflow,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios) as isize)],
        offset_to_top: -(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios) as isize),
        type_info: ptr::null(),
        slots: IosVtable {
            destroy: maglev_printing_visitor_ostream_vtable_destroy_3,
            delete: maglev_printing_visitor_ostream_vtable_delete_3,
        },
    },
));

unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_destroy(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_delete(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(96).cast::<ostream>().destroy()
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(96).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(96).cast::<rt::c_void>());
}
static MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [96],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable {
            destroy: maglev_printing_visitor_ostream_vtt_destroy,
            delete: maglev_printing_visitor_ostream_vtt_delete,
        },
    },
    rt::VTableOf {
        offsets: [-96],
        offset_to_top: -96,
        type_info: ptr::null(),
        slots: IosVtable {
            destroy: maglev_printing_visitor_ostream_vtt_destroy_2,
            delete: maglev_printing_visitor_ostream_vtt_delete_2,
        },
    },
));
pub static MAGLEV_PRINTING_VISITOR_OSTREAM_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE)),
    Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES)),
    Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE, 2)),
]);

impl MaglevPrintingVisitorOstream {
    pub unsafe fn overflow(&self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if self.previous_was_new_line {
            {
                let os = self.os;
                let targets = self.targets;
                rt::object!(t = SetUsizeAllocator::construct());
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, targets, t, t_2, false);
            }
            print_padding(self.os, self.padding_size);
        }
        rt::virtual_base::<ostream, ios>(self.os, -3).rdbuf().sputc(c as i8);
        self.m().previous_was_new_line = c == b'\n' as i32;
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineCountingStream {
    pub vptr: Ptr<rt::Table>,
    pub base_basic_streambuf: streambuf,
    pub os: Ptr<ostream>,
    pub current_line: i32,
    pub base_basic_ios: ios,
}

rt::derives!(LineCountingStream, base_basic_streambuf: streambuf);

impl LineCountingStream {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.destroy_base(LINE_COUNTING_STREAM_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base_basic_ios)).cast::<ios>().destroy();
    }

    #[inline]
    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        streambuf::destroy(self);
        self.p().cast::<ostream>().destroy_base(vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(&self, os: Ptr<ostream>) {
        self.p().cast::<u8>().add(offset_of!(Self, base_basic_ios)).cast::<ios>().construct();
        self.construct_base(LINE_COUNTING_STREAM_VTT.p().cast(), os);
    }

    #[inline]
    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, os: Ptr<ostream>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().base_basic_streambuf.vptr = Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTABLE, 1));
        self.p().cast::<ostream>().construct_base_with_sb(vtt.add(1), self.base_basic_streambuf.p());
        streambuf::construct(self);
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(3);
        self.m().base_basic_streambuf.vptr = Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTABLE, 1));
        self.m().os = os;
        self.m().current_line = 1;
    }

    #[inline]
    pub unsafe fn current_line(&self) -> i32 { self.current_line }

    #[inline]
    pub unsafe fn overflow(&self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if c == b'\n' as i32 {
            self.m().current_line = self.current_line.wrapping_add(1);
        }
        rt::virtual_base::<ostream, ios>(self.os, -3).rdbuf().sputc(c as i8);
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineCountingStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut LineCountingStream),
    pub delete: unsafe extern "C" fn(*mut LineCountingStream),
    pub overflow: unsafe fn(*mut LineCountingStream, i32) -> i32,
}

impl rt::Destroy for LineCountingStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut LineCountingStream) { LineCountingStream::destroy(&*this) }
}

unsafe extern "C" fn line_counting_stream_vtable_destroy(p0: *mut LineCountingStream) { (*p0).destroy() }
unsafe extern "C" fn line_counting_stream_vtable_delete(p0: *mut LineCountingStream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn line_counting_stream_vtable_destroy_2(p0: *mut streambuf) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(LineCountingStream, base_basic_streambuf))
        .cast::<LineCountingStream>()
        .destroy()
}
unsafe extern "C" fn line_counting_stream_vtable_delete_2(p0: *mut streambuf) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(LineCountingStream, base_basic_streambuf))
        .cast::<LineCountingStream>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_streambuf)).cast::<rt::c_void>(),
    );
}
unsafe extern "C" fn line_counting_stream_vtable_imbue(p0: *mut streambuf, p1: *const locale) {
    (*p0).imbue(Ptr::new(p1))
}
unsafe extern "C" fn line_counting_stream_vtable_setbuf(p0: *mut streambuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    let p_ = (*p0).setbuf(Ptr::new(p1), p2);
    p_.raw()
}
unsafe extern "C" fn line_counting_stream_vtable_seekoff(
    p0: *mut streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    (*p0).seekoff(p1, p2, p3)
}
unsafe extern "C" fn line_counting_stream_vtable_seekpos(p0: *mut streambuf, p1: streampos, p2: u32) -> streampos {
    (*p0).seekpos(p1, p2)
}
unsafe extern "C" fn line_counting_stream_vtable_sync(p0: *mut streambuf) -> i32 { (*p0).sync() }
unsafe extern "C" fn line_counting_stream_vtable_showmanyc(p0: *mut streambuf) -> isize { (*p0).showmanyc() }
unsafe extern "C" fn line_counting_stream_vtable_xsgetn(p0: *mut streambuf, p1: *mut i8, p2: isize) -> isize {
    (*p0).xsgetn(Ptr::new(p1), p2)
}
unsafe extern "C" fn line_counting_stream_vtable_underflow(p0: *mut streambuf) -> i32 { (*p0).underflow() }
unsafe extern "C" fn line_counting_stream_vtable_uflow(p0: *mut streambuf) -> i32 { (*p0).uflow() }
unsafe extern "C" fn line_counting_stream_vtable_pbackfail(p0: *mut streambuf, p1: i32) -> i32 { (*p0).pbackfail(p1) }
unsafe extern "C" fn line_counting_stream_vtable_xsputn(p0: *mut streambuf, p1: *const i8, p2: isize) -> isize {
    (*p0).xsputn(Ptr::new(p1), p2)
}
unsafe extern "C" fn line_counting_stream_vtable_overflow(p0: *mut streambuf, p1: i32) -> i32 {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(LineCountingStream, base_basic_streambuf))
        .cast::<LineCountingStream>()
        .overflow(p1)
}
unsafe extern "C" fn line_counting_stream_vtable_destroy_3(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)).cast::<LineCountingStream>().destroy()
}
unsafe extern "C" fn line_counting_stream_vtable_delete_3(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)).cast::<LineCountingStream>().destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)).cast::<rt::c_void>(),
    );
}
pub static LINE_COUNTING_STREAM_VTABLE: rt::Const<(
    rt::VTableOf<LineCountingStreamVtable, 1>,
    rt::VTable<StreambufVtable>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(LineCountingStream, base_basic_ios) as isize],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LineCountingStreamVtable {
            destroy: line_counting_stream_vtable_destroy,
            delete: line_counting_stream_vtable_delete,
            overflow: |p0, p1| unsafe { (*p0).overflow(p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LineCountingStream, base_basic_streambuf) as isize),
        type_info: ptr::null(),
        slots: StreambufVtable {
            destroy: line_counting_stream_vtable_destroy_2,
            delete: line_counting_stream_vtable_delete_2,
            imbue: line_counting_stream_vtable_imbue,
            setbuf: line_counting_stream_vtable_setbuf,
            seekoff: line_counting_stream_vtable_seekoff,
            seekpos: line_counting_stream_vtable_seekpos,
            sync: line_counting_stream_vtable_sync,
            showmanyc: line_counting_stream_vtable_showmanyc,
            xsgetn: line_counting_stream_vtable_xsgetn,
            underflow: line_counting_stream_vtable_underflow,
            uflow: line_counting_stream_vtable_uflow,
            pbackfail: line_counting_stream_vtable_pbackfail,
            xsputn: line_counting_stream_vtable_xsputn,
            overflow: line_counting_stream_vtable_overflow,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(LineCountingStream, base_basic_ios) as isize)],
        offset_to_top: -(offset_of!(LineCountingStream, base_basic_ios) as isize),
        type_info: ptr::null(),
        slots: IosVtable {
            destroy: line_counting_stream_vtable_destroy_3,
            delete: line_counting_stream_vtable_delete_3,
        },
    },
));

unsafe extern "C" fn line_counting_stream_vtt_destroy(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn line_counting_stream_vtt_delete(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn line_counting_stream_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy()
}
unsafe extern "C" fn line_counting_stream_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(88).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(88).cast::<rt::c_void>());
}
static LINE_COUNTING_STREAM_VTT_TABLES: rt::Const<(rt::VTableOf<OstreamVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [88],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: OstreamVtable { destroy: line_counting_stream_vtt_destroy, delete: line_counting_stream_vtt_delete },
        },
        rt::VTableOf {
            offsets: [-88],
            offset_to_top: -88,
            type_info: ptr::null(),
            slots: IosVtable { destroy: line_counting_stream_vtt_destroy_2, delete: line_counting_stream_vtt_delete_2 },
        },
    ));
pub static LINE_COUNTING_STREAM_VTT: rt::Const<[Ptr<rt::Table>; 4]> = rt::Const::new([
    Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTABLE)),
    Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTT_TABLES)),
    Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTT_TABLES, 1)),
    Ptr::new(rt::table!(LINE_COUNTING_STREAM_VTABLE, 2)),
]);

impl MaglevPrintingVisitor {
    pub unsafe fn construct(&self, os: Ptr<ostream>, graph: Ptr<Graph>, phase: MaglevPhase) {
        self.m().os = os;
        self.m().counting_stream = os.cast();
        let p = rt::operator_new(size_of::<MaglevPrintingVisitorOstream>()).cast::<MaglevPrintingVisitorOstream>();
        p.construct(self.os, self.targets.p());
        self.m().os_for_additional_info = unique_ptr::<ostream, default_delete<ostream>>::with_ptr(p.cast());
        self.loop_headers.construct();
        self.m().targets = vector::<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>::new();
        self.m().max_node_id = INVALID_NODE_ID;
        self.m().existing_provenance = MaglevGraphLabellerProvenance::new();
        self.m().phase = phase;
        self.m().is_maglev = !graph.compilation_info().is_turbolev();
    }

    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        print_str(self.os, c"Graph\n\n".p());
        for block in rt::values(graph.begin(), graph.end()) {
            if block.control_node().is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                self.loop_headers.insert_move(Ptr::to(&mut (*block.control_node()).cast_mut::<JumpLoop>().target()));
            }
            if self.max_node_id == INVALID_NODE_ID {
                if self.has_regalloc_data() && block.control_node().has_id() {
                    self.m().max_node_id = block.control_node().id();
                }
            } else {
                self.m().max_node_id = self.max_node_id.max(block.control_node().id());
            }
        }
        // Precalculate the maximum number of targets.
        let mut block_it = graph.begin();
        while block_it != graph.end() {
            let block = *block_it;
            replace(self.targets.begin_mut(), self.targets.end_mut(), block.p(), Ptr::to(&mut Ptr::null()));
            if ne_tree_const_iterator(self.loop_headers.find_mut(block.p()), self.loop_headers.end_mut()) {
                add_target(self.targets.p(), block);
            }
            let node = block.control_node();
            if node.is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
                let target = (*node).cast_mut::<JumpLoop>().target();
                replace(self.targets.begin_mut(), self.targets.end_mut(), target.p(), Ptr::to(&mut Ptr::null()));
            } else if node.is_unconditional_control_node() {
                add_target_if_not_next(
                    self.targets.p(),
                    (*node).cast_mut::<UnconditionalControlNode>().target(),
                    *block_it.add(1),
                    Ptr::null(),
                );
            } else if node.is_branch_control_node() {
                add_target_if_not_next(
                    self.targets.p(),
                    (*node).cast_mut::<BranchControlNode>().if_true(),
                    *block_it.add(1),
                    Ptr::null(),
                );
                add_target_if_not_next(
                    self.targets.p(),
                    (*node).cast_mut::<BranchControlNode>().if_false(),
                    *block_it.add(1),
                    Ptr::null(),
                );
            } else if node.is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>() {
                let mut i: i32 = 0;
                while i < (*node).cast_mut::<Switch>().size() {
                    let target = (*node).cast_mut::<Switch>().targets().offset(i as isize);
                    add_target_if_not_next(self.targets.p(), target.block_ptr(), *block_it.add(1), Ptr::null());
                    i += 1;
                }
                if (*node).cast_mut::<Switch>().has_fallthrough() {
                    let fallthrough_target = (*node).cast_mut::<Switch>().fallthrough();
                    add_target_if_not_next(self.targets.p(), fallthrough_target, *block_it.add(1), Ptr::null());
                }
            }
            block_it = block_it.add(1);
        }
        // DCHECK(std::all_of(targets.begin(), targets.end(), [](BasicBlock* block) { return block == nullptr; }));
    }

    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        let mut loop_position: usize = usize::MAX;
        if self.loop_headers.erase_value::<__tree_node<Ptr<BasicBlock>, Ptr<BasicBlock>>>(block.p()) > 0 {
            loop_position = add_target(self.targets.p(), block);
        }
        let mut saw_start = false;
        let mut current_color: i32 = -1;
        let mut line_color: i32 = -1;
        let mut i: usize = 0;
        while i < self.targets.size() {
            let mut desired_color = line_color;
            let c = Connection::new();
            if saw_start {
                c.add_horizontal();
            }
            // If this is one of the arrows pointing to this block, terminate the
            // line by connecting it rightwards.
            if *self.targets.index_mut(i) == block {
                // Update the color of the line.
                desired_color = (i % 6 + 1) as i32;
                line_color = desired_color;
                c.connect(RIGHT);
                // If this is the loop header, go down instead of up and don't clear
                // the target.
                if i == loop_position {
                    c.connect(BOTTOM);
                } else {
                    c.connect(TOP);
                    *self.targets.index_mut(i).m() = Ptr::null();
                }
                saw_start = true;
            } else if c.connected == 0 && !(*self.targets.index_mut(i)).is_null() {
                // If this is another arrow, connect it, but only if that doesn't
                // clobber any existing drawing. Set the current color, but don't update
                // the overall color.
                desired_color = (i % 6 + 1) as i32;
                c.add_vertical();
            }
            if V8_FLAGS.log_colour.to_value() && current_color != desired_color && desired_color != -1 {
                print_str(print_str(self.os, c"\x1b[0;3".p()).shl_i32(desired_color), c"m".p());
                current_color = desired_color;
            }
            print_connection(self.os, c);
            i += 1;
        }
        print_str(self.os, if saw_start { c"►".p() } else { c" ".p() });
        if V8_FLAGS.log_colour.to_value() {
            print_str(self.os, c"\x1b[0m".p());
        }
        print_str(self.os, c"Block b".p()).shl_u32(block.id());
        if block.has_state() && block.state().is_resumable_loop() {
            print_str(self.os, c" (resumable)".p());
        }
        if block.is_exception_handler_block() {
            print_str(self.os, c" (exception handler)".p());
        }
        if block.is_loop() && block.has_state() {
            if block.state().is_loop_with_peeled_iteration() {
                print_str(self.os, c" peeled".p());
            }
            let loop_effects = block.state().as_loop_header().loop_effects();
            if !loop_effects.is_null() {
                print_str(self.os, c" (effects:".p());
                if loop_effects.unstable_aspects_cleared {
                    print_str(self.os, c" ua".p());
                }
                if loop_effects.elements_kind_transitioned {
                    print_str(self.os, c" et".p());
                }
                if loop_effects.context_slot_written.size() != 0 {
                    print_str(self.os, c" c".p()).shl_usize(loop_effects.context_slot_written.size());
                }
                if loop_effects.objects_written.size() != 0 {
                    print_str(self.os, c" o".p()).shl_usize(loop_effects.objects_written.size());
                }
                if loop_effects.keys_cleared.size() != 0 {
                    print_str(self.os, c" k".p()).shl_usize(loop_effects.keys_cleared.size());
                }
                print_str(self.os, c")".p());
            }
        }
        print_str(self.os, c"\n".p());
        MaglevPrintingVisitorOstream::cast(self.os_for_additional_info).set_padding(1);
        BlockProcessResult::Continue
    }
}

pub unsafe fn print_input_location_and_advance(
    os: Ptr<ostream>,
    node: Ptr<ValueNode>,
    input_location: Ptr<Ptr<InputLocation>>,
) {
    let allocation = node.try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
    if !allocation.is_null() {
        if allocation.has_been_analysed() && allocation.has_been_elided() {
            print_str(os, c"(elided)".p());
            return;
        }
    }
    if !(*input_location).is_null() {
        print_instruction_operand(os, (*input_location).operand_mut());
        *input_location.m() = (*input_location).add(1);
    }
}

pub unsafe fn print_single_deopt_frame(
    os: Ptr<ostream>,
    frame: Ptr<DeoptFrame>,
    current_input_location: Ptr<Ptr<InputLocation>>,
    lazy_deopt_info_if_top_frame: Ptr<LazyDeoptInfo>,
) {
    match frame.type_() {
        FrameType::InterpretedFrame => {
            print_bytecode_offset(print_str(os, c"@".p()), frame.as_interpreted().bytecode_position());
            if !V8_FLAGS.print_maglev_deopt_verbose.to_value() {
                let mut count: i32 = 0;
                frame.as_interpreted().frame_state().for_each_value(frame.as_interpreted().unit(), {
                    let count = count.p();
                    move |node: Ptr<ValueNode>, reg: Register| {
                        *count.m() = (*count).wrapping_add(1);
                    }
                });
                print_str(print_str(os, c" (".p()).shl_i32(count), c" live vars)".p());
                return;
            }
            print_str(os, c" : {".p());
            print_str(
                print_print_node_label(
                    print_str(os, c"<closure>:".p()),
                    Ptr::to(&mut PrintNodeLabel::new(frame.as_interpreted().closure().base.base.p())),
                ),
                c":".p(),
            );
            print_input_location_and_advance(os, frame.as_interpreted().closure(), current_input_location);
            frame.as_interpreted().frame_state().for_each_value(
                frame.as_interpreted().unit(),
                move |node: Ptr<ValueNode>, reg: Register| {
                    {
                        let a = print_str(os, c", ".p());
                        rt::object!(string, t = reg.to_string());
                        print_str(print_string(a, t), c":".p());
                    }
                    if !lazy_deopt_info_if_top_frame.is_null() && lazy_deopt_info_if_top_frame.is_result_register(reg) {
                        print_str(os, c"<result>".p());
                        if !(*current_input_location).is_null() {
                            *current_input_location.m() = (*current_input_location).add(1);
                        }
                    } else {
                        print_str(
                            print_print_node_label(os, Ptr::to(&mut PrintNodeLabel::new(node.base.base.p()))),
                            c":".p(),
                        );
                        print_input_location_and_advance(os, node, current_input_location);
                    }
                },
            );
            print_str(os, c"}".p());
        }
        FrameType::ConstructInvokeStubFrame => {
            print_str(os, c"@ConstructInvokeStub".p());
            if !V8_FLAGS.print_maglev_deopt_verbose.to_value() {
                return;
            }
            print_str(os, c" : {".p());
            print_str(
                print_print_node_label(
                    print_str(os, c"<this>:".p()),
                    Ptr::to(&mut PrintNodeLabel::new(frame.as_construct_stub().receiver().base.base.p())),
                ),
                c":".p(),
            );
            print_input_location_and_advance(os, frame.as_construct_stub().receiver(), current_input_location);
            print_str(
                print_print_node_label(
                    print_str(os, c", <context>:".p()),
                    Ptr::to(&mut PrintNodeLabel::new(frame.as_construct_stub().context().base.base.p())),
                ),
                c":".p(),
            );
            print_input_location_and_advance(os, frame.as_construct_stub().context(), current_input_location);
            print_str(os, c"}".p());
        }
        FrameType::InlinedArgumentsFrame => {
            print_bytecode_offset(print_str(os, c"@".p()), frame.as_inlined_arguments().bytecode_position());
            if !V8_FLAGS.print_maglev_deopt_verbose.to_value() {
                return;
            }
            print_str(os, c" : {".p());
            let arguments = frame.as_inlined_arguments().arguments();
            // DCHECK_GT(arguments.size(), 0);
            print_str(
                print_print_node_label(
                    print_str(os, c"<this>:".p()),
                    Ptr::to(&mut PrintNodeLabel::new((*arguments.index(0)).base.base.p())),
                ),
                c":".p(),
            );
            print_input_location_and_advance(os, *arguments.index(0), current_input_location);
            if arguments.size() > 1 {
                print_str(os, c", ".p());
            }
            for i in 1..arguments.size() {
                print_str(
                    print_print_node_label(
                        print_str(print_str(os, c"a".p()).shl_usize(i - 1), c":".p()),
                        Ptr::to(&mut PrintNodeLabel::new((*arguments.index(i)).base.base.p())),
                    ),
                    c":".p(),
                );
                print_input_location_and_advance(os, *arguments.index(i), current_input_location);
                print_str(os, c", ".p());
            }
            print_str(os, c"}".p());
        }
        FrameType::BuiltinContinuationFrame => {
            print_str(print_str(os, c"@".p()), Builtins::name(*frame.as_builtin_continuation().builtin_id()));
            if !V8_FLAGS.print_maglev_deopt_verbose.to_value() {
                return;
            }
            print_str(os, c" : {".p());
            let mut arg_index: i32 = 0;
            let range = frame.as_builtin_continuation().parameters();
            for node in rt::values(range.begin(), range.end()) {
                print_str(
                    print_print_node_label(
                        print_str(print_str(os, c"a".p()).shl_i32(arg_index), c":".p()),
                        Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
                    ),
                    c":".p(),
                );
                print_input_location_and_advance(os, node, current_input_location);
                arg_index = arg_index.wrapping_add(1);
                print_str(os, c", ".p());
            }
            print_str(
                print_print_node_label(
                    print_str(os, c"<context>:".p()),
                    Ptr::to(&mut PrintNodeLabel::new(frame.as_builtin_continuation().context().base.base.p())),
                ),
                c":".p(),
            );
            print_input_location_and_advance(os, frame.as_builtin_continuation().context(), current_input_location);
            print_str(os, c"}".p());
        }
    }
    if V8_FLAGS.print_maglev_deopt_verbose.to_value() {
        print_str(print_str(os, c" (addr:".p()).shl_void(frame.cast()), c")".p());
    }
}

pub unsafe fn print_virtual_object(os: Ptr<ostream>, vobj: Ptr<VirtualObject>) {
    print_str(os, c"[".p());
    let mut is_first = true;
    vobj.for_each_slot_closure_2::<ValueNode, Field>(
        {
            let is_first = is_first.p();
            move |value_node: Ptr<ValueNode>, desc: Field| -> bool {
                match desc.type_ {
                    FieldType::Tagged | FieldType::TrustedPointer | FieldType::Int32 | FieldType::Float64 => {
                        if !*is_first {
                            print_str(os, c",".p());
                        }
                        *is_first.m() = false;
                        print_print_node_label(os, Ptr::to(&mut PrintNodeLabel::new(value_node.base.base.p())));
                        let nested =
                            value_node.try_cast_mut::<VirtualObject, { NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>();
                        if !nested.is_null() {
                            print_str(os, c"=VO".p());
                            print_virtual_object(os, nested);
                        }
                    }
                    FieldType::None => {
                        unreachable!();
                    }
                }
                true
            }
        },
        ForEachSlotIterationMode::Default,
    );
    print_str(os, c"]".p());
}

pub unsafe fn print_virtual_objects(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    frame: Ptr<DeoptFrame>,
    max_node_id: i32,
) {
    if !V8_FLAGS.trace_deopt_verbose.to_value() {
        return;
    }
    {
        rt::object!(t = SetUsizeAllocator::construct());
        rt::object!(t_2 = SetBasicBlock::construct());
        print_vertical_arrows(os, targets, t, t_2, false);
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  │       VOs : { ".p());
    let virtual_objects = frame.get_virtual_objects();
    let begin = virtual_objects.begin();
    let end = virtual_objects.end();
    while begin.ne(end) {
        let vo = *begin.deref();
        print_str(print_print_node_label(os, Ptr::to(&mut PrintNodeLabel::new(vo.cast()))), c"=".p());
        print_virtual_object(os, vo);
        print_str(os, c";".p());
        begin.inc();
    }
    print_str(os, c"}\n".p());
}

pub unsafe fn print_deopt_info_input_location(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    deopt_info: Ptr<DeoptInfo>,
    max_node_id: i32,
) {
}

pub unsafe fn recursive_print_eager_deopt(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    frame: Ptr<DeoptFrame>,
    max_node_id: i32,
    current_input_location: Ptr<Ptr<InputLocation>>,
) {
    if !frame.parent().is_null() {
        recursive_print_eager_deopt(
            os,
            Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
            frame.parent(),
            max_node_id,
            current_input_location,
        );
    }
    {
        rt::object!(t = SetUsizeAllocator::construct());
        rt::object!(t_2 = SetBasicBlock::construct());
        print_vertical_arrows(os, targets, t, t_2, false);
    }
    print_padding_u32(os, max_node_id as u32, 0);
    if frame.parent().is_null() {
        print_str(os, c"  ↱ eager ".p());
    } else {
        print_str(os, c"  │       ".p());
    }
    print_single_deopt_frame(os, frame, current_input_location, Ptr::null());
    print_str(os, c"\n".p());
    print_virtual_objects(os, Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0), frame, max_node_id);
}

pub unsafe fn print_eager_deopt(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    node: Ptr<NodeBase>,
    max_node_id: i32,
) {
    let deopt_info = node.eager_deopt_info_mut();
    let mut current_input_location: Ptr<InputLocation> = Ptr::null();
    if deopt_info.has_input_locations() {
        current_input_location = deopt_info.input_locations();
    }
    print_deopt_info_input_location(
        os,
        Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
        deopt_info.cast(),
        max_node_id,
    );
    recursive_print_eager_deopt(
        os,
        Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
        deopt_info.top_frame_mut(),
        max_node_id,
        current_input_location.p(),
    );
}

pub unsafe fn maybe_print_eager_deopt(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    node: Ptr<NodeBase>,
    max_node_id: i32,
) {
    if node.properties().has_eager_deopt_info() {
        print_eager_deopt(os, Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0), node, max_node_id);
    }
}

pub unsafe fn recursive_print_lazy_deopt(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    frame: Ptr<DeoptFrame>,
    max_node_id: i32,
    current_input_location: Ptr<Ptr<InputLocation>>,
) {
    if !frame.parent().is_null() {
        recursive_print_lazy_deopt(
            os,
            Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
            frame.parent(),
            max_node_id,
            current_input_location,
        );
    }
    {
        rt::object!(t = SetUsizeAllocator::construct());
        rt::object!(t_2 = SetBasicBlock::construct());
        print_vertical_arrows(os, targets, t, t_2, false);
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  │      ".p());
    print_single_deopt_frame(os, frame, current_input_location, Ptr::null());
    print_str(os, c"\n".p());
    print_virtual_objects(os, Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0), frame, max_node_id);
}

pub unsafe fn print_lazy_deopt<NodeT: Copy>(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    node: Ptr<NodeT>,
    max_node_id: i32,
) {
    let deopt_info = node.cast::<NodeBase>().lazy_deopt_info_mut();
    let mut current_input_location: Ptr<InputLocation> = Ptr::null();
    if deopt_info.has_input_locations() {
        current_input_location = deopt_info.input_locations();
    }
    print_deopt_info_input_location(
        os,
        Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
        deopt_info.cast(),
        max_node_id,
    );
    let top_frame = deopt_info.top_frame_mut();
    if !top_frame.parent().is_null() {
        recursive_print_lazy_deopt(
            os,
            Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
            top_frame.parent(),
            max_node_id,
            current_input_location.p(),
        );
    }
    {
        rt::object!(t = SetUsizeAllocator::construct());
        rt::object!(t_2 = SetBasicBlock::construct());
        print_vertical_arrows(os, targets, t, t_2, false);
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  ↳ lazy ".p());
    print_single_deopt_frame(os, top_frame, current_input_location.p(), deopt_info);
    print_str(os, c"\n".p());
    print_virtual_objects(os, Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0), top_frame, max_node_id);
}

pub unsafe fn print_exception_handler_point<NodeT: Copy>(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    node: Ptr<NodeT>,
    max_node_id: i32,
) {
    // If no handler info, then we cannot throw.
    let info = node.cast::<NodeBase>().exception_handler_info_mut();
    if !info.has_exception_handler() || info.should_lazy_deopt() {
        return;
    }
    let block = info.catch_block();
    // DCHECK(block->is_exception_handler_block());
    if !block.has_phi() {
        {
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, targets, t, t_2, false);
        }
        print_padding_u32(os, max_node_id as u32, 0);
        print_str(print_str(os, c"  ↳ throw (b".p()).shl_u32(block.id()), c")\n".p());
        return;
    }
    let first_phi = block.phis().first();
    check_not_null!(first_phi, c"(first_phi) != nullptr");
    let handler_offset = first_phi.merge_state_mut().merge_offset();
    // The exception handler liveness should be a subset of lazy_deopt_info one.
    let liveness = block.state().frame_state().liveness();
    let lazy_frame = node.cast::<NodeBase>().lazy_deopt_info_mut().get_frame_for_exception_handler(info);
    {
        rt::object!(t = SetUsizeAllocator::construct());
        rt::object!(t_2 = SetBasicBlock::construct());
        print_vertical_arrows(os, targets, t, t_2, false);
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(
        print_str(print_str(os, c"  ↳ throw @".p()).shl_i32(handler_offset), c" (b".p()).shl_u32(block.id()),
        c") : {".p(),
    );
    let mut first = true;
    lazy_frame.frame_state().for_each_value(lazy_frame.unit(), {
        let first = first.p();
        move |node: Ptr<ValueNode>, reg: Register| {
            if !reg.is_parameter() && !liveness.register_is_live(reg.index()) {
                // Skip, since not live at the handler offset.
                return;
            }
            if *first {
                *first.m() = false;
            } else {
                print_str(os, c", ".p());
            }
            rt::object!(string, t = reg.to_string());
            print_print_node_label(
                print_str(print_string(os, t), c":".p()),
                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
            );
        }
    });
    print_str(os, c"}\n".p());
}

pub unsafe fn maybe_print_lazy_deopt_or_exception_handler(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    node: Ptr<NodeBase>,
    max_node_id: i32,
) {
    match node.opcode() {
        Opcode::AssertInt32 => {}
        Opcode::AssertRangeInt32 => {}
        Opcode::AssertRangeFloat64 => {}
        Opcode::CheckDynamicValue => {}
        Opcode::CheckInt32IsSmi => {}
        Opcode::CheckUint32IsSmi => {}
        Opcode::CheckIntPtrIsSmi => {}
        Opcode::CheckFloat64IsSmi => {}
        Opcode::CheckHoleyFloat64IsSmi => {}
        Opcode::CheckHeapObject => {}
        Opcode::CheckInt32Condition => {}
        Opcode::CheckCacheIndicesNotCleared => {}
        Opcode::CheckJSDataViewBounds => {}
        Opcode::CheckTypedArrayBounds => {}
        Opcode::CheckTypedArrayValid => {}
        Opcode::CheckMaps => {}
        Opcode::CheckHomomorphicMap => {}
        Opcode::CheckMapsWithMigrationAndDeopt => {}
        Opcode::CheckMapsWithMigration => {}
        Opcode::CheckMapsWithAlreadyLoadedMap => {}
        Opcode::CheckDetectableCallable => {}
        Opcode::CheckJSReceiverOrNullOrUndefined => {}
        Opcode::CheckNotHole => {}
        Opcode::CheckNotUndefined => {}
        Opcode::CheckHoleyFloat64NotHoleOrUndefined => {}
        Opcode::CheckNumber => {}
        Opcode::CheckSmi => {}
        Opcode::CheckString => {}
        Opcode::CheckStringOrStringWrapper => {}
        Opcode::CheckStringOrOddball => {}
        Opcode::CheckSymbol => {}
        Opcode::CheckValue => {}
        Opcode::CheckValueEqualsInt32 => {}
        Opcode::CheckFloat64SameValue => {}
        Opcode::CheckValueEqualsString => {}
        Opcode::CheckInstanceType => {}
        Opcode::Dead => {}
        Opcode::DebugBreak => {}
        Opcode::Retain => {}
        Opcode::MajorGCForCompilerTesting => {}
        Opcode::FunctionEntryStackCheck => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<FunctionEntryStackCheck>(),
                max_node_id,
            );
        }
        Opcode::GeneratorStore => {}
        Opcode::StoreMap => {}
        Opcode::StoreFixedArrayElementWithWriteBarrier => {}
        Opcode::StoreFixedArrayElementNoWriteBarrier => {}
        Opcode::StoreFixedDoubleArrayElement => {}
        Opcode::StoreFixedDoubleArrayHole => {}
        Opcode::StoreFixedHoleyDoubleArrayElement => {}
        Opcode::StoreInt32 => {}
        Opcode::StoreFloat64 => {}
        Opcode::StoreIntTypedArrayElement => {}
        Opcode::StoreDoubleTypedArrayElement => {}
        Opcode::StoreIntConstantTypedArrayElement => {}
        Opcode::StoreDoubleConstantTypedArrayElement => {}
        Opcode::StoreInt32DataViewElement => {}
        Opcode::StoreDoubleDataViewElement => {}
        Opcode::StoreTaggedFieldNoWriteBarrier => {}
        Opcode::StoreTaggedFieldWithWriteBarrier => {}
        Opcode::StoreSmiContextCell => {}
        Opcode::StoreInt32ContextCell => {}
        Opcode::StoreFloat64ContextCell => {}
        Opcode::StoreContextSlotWithWriteBarrier => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StoreContextSlotWithWriteBarrier>(),
                max_node_id,
            );
        }
        Opcode::StoreTrustedPointerFieldWithWriteBarrier => {}
        Opcode::HandleNoHeapWritesInterrupt => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<HandleNoHeapWritesInterrupt>(),
                max_node_id,
            );
        }
        Opcode::ReduceInterruptBudgetForLoop => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ReduceInterruptBudgetForLoop>(),
                max_node_id,
            );
        }
        Opcode::ReduceInterruptBudgetForReturn => {}
        Opcode::ThrowReferenceErrorIfTdzHole => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowReferenceErrorIfTdzHole>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowReferenceErrorIfTdzHole>(),
                max_node_id,
            );
        }
        Opcode::ThrowSuperNotCalledIfTdzHole => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowSuperNotCalledIfTdzHole>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowSuperNotCalledIfTdzHole>(),
                max_node_id,
            );
        }
        Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowSuperAlreadyCalledIfNotTdzHole>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowSuperAlreadyCalledIfNotTdzHole>(),
                max_node_id,
            );
        }
        Opcode::ThrowIfNotCallable => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowIfNotCallable>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowIfNotCallable>(),
                max_node_id,
            );
        }
        Opcode::ThrowIfNotSuperConstructor => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowIfNotSuperConstructor>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ThrowIfNotSuperConstructor>(),
                max_node_id,
            );
        }
        Opcode::TransitionElementsKindOrCheckMap => {}
        Opcode::SetContinuationPreservedEmbedderData => {}
        Opcode::FulfillPromise => {}
        Opcode::CheckMaglevType => {}
        Opcode::Trap => {}
        Opcode::ConstantGapMove => {}
        Opcode::GapMove => {}
        Opcode::TransitionAndStoreArrayElement => {}
        Opcode::TurbofanStaticAssert => {}
        Opcode::AssertPeeled => {}
        Opcode::AssertEscapeAnalysisElided => {}
        Opcode::AssumeMap => {}
        Opcode::AssumeType => {}
        Opcode::Identity => {}
        Opcode::DeadValue => {}
        Opcode::AllocationBlock => {}
        Opcode::ArgumentsElements => {}
        Opcode::ArgumentsLength => {}
        Opcode::RestLength => {}
        Opcode::Call => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Call>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Call>(),
                max_node_id,
            );
        }
        Opcode::CallBuiltin => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallBuiltin>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallBuiltin>(),
                max_node_id,
            );
        }
        Opcode::CallForwardVarargs => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallForwardVarargs>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallForwardVarargs>(),
                max_node_id,
            );
        }
        Opcode::CallRuntime => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallRuntime>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallRuntime>(),
                max_node_id,
            );
        }
        Opcode::CallWithArrayLike => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallWithArrayLike>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallWithArrayLike>(),
                max_node_id,
            );
        }
        Opcode::CallWithSpread => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallWithSpread>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallWithSpread>(),
                max_node_id,
            );
        }
        Opcode::CallKnownApiFunction => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownApiFunction>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownApiFunction>(),
                max_node_id,
            );
        }
        Opcode::CallKnownBuiltin => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownBuiltin>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownBuiltin>(),
                max_node_id,
            );
        }
        Opcode::CallKnownJSFunction => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownJSFunction>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallKnownJSFunction>(),
                max_node_id,
            );
        }
        Opcode::CallSelf => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallSelf>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CallSelf>(),
                max_node_id,
            );
        }
        Opcode::Construct => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Construct>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Construct>(),
                max_node_id,
            );
        }
        Opcode::ConstructForwardVarargs => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ConstructForwardVarargs>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ConstructForwardVarargs>(),
                max_node_id,
            );
        }
        Opcode::CheckConstructResult => {}
        Opcode::CheckDerivedConstructResult => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CheckDerivedConstructResult>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CheckDerivedConstructResult>(),
                max_node_id,
            );
        }
        Opcode::ConstructWithSpread => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ConstructWithSpread>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ConstructWithSpread>(),
                max_node_id,
            );
        }
        Opcode::ConvertReceiver => {}
        Opcode::ConvertHoleToUndefined => {}
        Opcode::CreateArrayLiteral => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateArrayLiteral>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateArrayLiteral>(),
                max_node_id,
            );
        }
        Opcode::CreateShallowArrayLiteral => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateShallowArrayLiteral>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateShallowArrayLiteral>(),
                max_node_id,
            );
        }
        Opcode::CreateObjectLiteral => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateObjectLiteral>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateObjectLiteral>(),
                max_node_id,
            );
        }
        Opcode::CreateShallowObjectLiteral => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateShallowObjectLiteral>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateShallowObjectLiteral>(),
                max_node_id,
            );
        }
        Opcode::CreateFunctionContext => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateFunctionContext>(),
                max_node_id,
            );
        }
        Opcode::CreateClosure => {}
        Opcode::FastCreateClosure => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<FastCreateClosure>(),
                max_node_id,
            );
        }
        Opcode::CreateRegExpLiteral => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateRegExpLiteral>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<CreateRegExpLiteral>(),
                max_node_id,
            );
        }
        Opcode::DeleteProperty => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DeleteProperty>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DeleteProperty>(),
                max_node_id,
            );
        }
        Opcode::EnsureWritableFastElements => {}
        Opcode::ExtendPropertiesBackingStore => {}
        Opcode::InlinedAllocation => {}
        Opcode::ForInPrepare => {}
        Opcode::ForInNext => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ForInNext>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ForInNext>(),
                max_node_id,
            );
        }
        Opcode::GeneratorRestoreRegister => {}
        Opcode::GetIterator => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetIterator>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetIterator>(),
                max_node_id,
            );
        }
        Opcode::GetSecondReturnedValue => {}
        Opcode::GetTemplateObject => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetTemplateObject>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetTemplateObject>(),
                max_node_id,
            );
        }
        Opcode::HasInPrototypeChain => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<HasInPrototypeChain>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<HasInPrototypeChain>(),
                max_node_id,
            );
        }
        Opcode::InitialValue => {}
        Opcode::LoadTaggedField => {}
        Opcode::LoadContextSlotNoCells => {}
        Opcode::LoadContextSlot => {}
        Opcode::LoadFloat64 => {}
        Opcode::LoadInt32 => {}
        Opcode::LoadTaggedFieldByFieldIndex => {}
        Opcode::LoadFixedArrayElement => {}
        Opcode::LoadFixedDoubleArrayElement => {}
        Opcode::LoadHoleyFixedDoubleArrayElement => {}
        Opcode::LoadInt32DataViewElement => {}
        Opcode::LoadUint32DataViewElement => {}
        Opcode::LoadDoubleDataViewElement => {}
        Opcode::LoadTypedArrayLength => {}
        Opcode::LoadDataViewByteLength => {}
        Opcode::LoadDataViewDataPointer => {}
        Opcode::LoadSignedIntTypedArrayElement => {}
        Opcode::LoadUnsignedIntTypedArrayElement => {}
        Opcode::LoadDoubleTypedArrayElement => {}
        Opcode::LoadSignedIntConstantTypedArrayElement => {}
        Opcode::LoadUnsignedIntConstantTypedArrayElement => {}
        Opcode::LoadDoubleConstantTypedArrayElement => {}
        Opcode::LoadEnumCacheLength => {}
        Opcode::LoadGlobal => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadGlobal>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadGlobal>(),
                max_node_id,
            );
        }
        Opcode::LoadNamedGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadNamedGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadNamedGeneric>(),
                max_node_id,
            );
        }
        Opcode::LoadNamedFromSuperGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadNamedFromSuperGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadNamedFromSuperGeneric>(),
                max_node_id,
            );
        }
        Opcode::LoadDictionaryField => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadDictionaryField>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<LoadDictionaryField>(),
                max_node_id,
            );
        }
        Opcode::MaybeGrowFastElements => {}
        Opcode::MigrateMapIfNeeded => {}
        Opcode::SetNamedGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<SetNamedGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<SetNamedGeneric>(),
                max_node_id,
            );
        }
        Opcode::DefineNamedOwnGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DefineNamedOwnGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DefineNamedOwnGeneric>(),
                max_node_id,
            );
        }
        Opcode::StoreInArrayLiteralGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StoreInArrayLiteralGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StoreInArrayLiteralGeneric>(),
                max_node_id,
            );
        }
        Opcode::StoreGlobal => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StoreGlobal>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StoreGlobal>(),
                max_node_id,
            );
        }
        Opcode::GetKeyedGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetKeyedGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GetKeyedGeneric>(),
                max_node_id,
            );
        }
        Opcode::SetKeyedGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<SetKeyedGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<SetKeyedGeneric>(),
                max_node_id,
            );
        }
        Opcode::DefineKeyedOwnGeneric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DefineKeyedOwnGeneric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<DefineKeyedOwnGeneric>(),
                max_node_id,
            );
        }
        Opcode::Phi => {}
        Opcode::RegisterInput => {}
        Opcode::CheckedInternalizedString => {}
        Opcode::TruncateCheckedNumberAsSafeIntToInt32 => {}
        Opcode::TruncateUnsafeNumberAsSafeIntToInt32 => {}
        Opcode::TruncateFloat64AsSafeIntToInt32 => {}
        Opcode::TruncateHoleyFloat64AsSafeIntToInt32 => {}
        Opcode::TruncateCheckedNumberOrOddballToInt32 => {}
        Opcode::TruncateUnsafeNumberOrOddballToInt32 => {}
        Opcode::TruncateFloat64ToInt32 => {}
        Opcode::TruncateHoleyFloat64ToInt32 => {}
        Opcode::TruncateUint32ToInt32 => {}
        Opcode::Int32ToUint8Clamped => {}
        Opcode::Uint32ToUint8Clamped => {}
        Opcode::Float64ToUint8Clamped => {}
        Opcode::CheckedNumberOrOddballToUint8Clamped => {}
        Opcode::Int32CountLeadingZeros => {}
        Opcode::TaggedCountLeadingZeros => {}
        Opcode::Float64CountLeadingZeros => {}
        Opcode::IntPtrToBoolean => {}
        Opcode::CheckedNumberOrOddballToFloat64 => {}
        Opcode::CheckedNumberOrOddballToHoleyFloat64 => {}
        Opcode::UnsafeNumberOrOddballToFloat64 => {}
        Opcode::UnsafeNumberOrOddballToHoleyFloat64 => {}
        Opcode::UnsafeHoleyFloat64ToFloat64 => {}
        Opcode::UnsafeFloat64ToHoleyFloat64 => {}
        Opcode::Float64ToSilencedFloat64 => {}
        Opcode::HoleyFloat64IsUndefinedOrHole => {}
        Opcode::LogicalNot => {}
        Opcode::SetPendingMessage => {}
        Opcode::StringAt => {}
        Opcode::StringEqual => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StringEqual>(),
                max_node_id,
            );
        }
        Opcode::StringLength => {}
        Opcode::StringConcat => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StringConcat>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StringConcat>(),
                max_node_id,
            );
        }
        Opcode::StringIndexOf => {}
        Opcode::StringLocaleCompareIntl => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StringLocaleCompareIntl>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<StringLocaleCompareIntl>(),
                max_node_id,
            );
        }
        Opcode::ConsStringMap => {}
        Opcode::UnwrapStringWrapper => {}
        Opcode::ToBoolean => {}
        Opcode::ToBooleanLogicalNot => {}
        Opcode::AllocateElementsArray => {}
        Opcode::TaggedEqual => {}
        Opcode::TaggedNotEqual => {}
        Opcode::TestInstanceOf => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<TestInstanceOf>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<TestInstanceOf>(),
                max_node_id,
            );
        }
        Opcode::TestUndetectable => {}
        Opcode::TestTypeOf => {}
        Opcode::ToName => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToName>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToName>(),
                max_node_id,
            );
        }
        Opcode::ToNumberOrNumeric => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToNumberOrNumeric>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToNumberOrNumeric>(),
                max_node_id,
            );
        }
        Opcode::ToObject => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToObject>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToObject>(),
                max_node_id,
            );
        }
        Opcode::ToString => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToString>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ToString>(),
                max_node_id,
            );
        }
        Opcode::TransitionElementsKind => {}
        Opcode::Int32ToString => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Int32ToString>(),
                max_node_id,
            );
        }
        Opcode::Float64ToString => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Float64ToString>(),
                max_node_id,
            );
        }
        Opcode::SmiToString => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<SmiToString>(),
                max_node_id,
            );
        }
        Opcode::NumberToString => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<NumberToString>(),
                max_node_id,
            );
        }
        Opcode::UpdateJSArrayLength => {}
        Opcode::VirtualObject => {}
        Opcode::GetContinuationPreservedEmbedderData => {}
        Opcode::ReturnedValue => {}
        Opcode::StringSlice => {}
        Opcode::StringSubstring => {}
        Opcode::HeapConstant => {}
        Opcode::Float64Constant => {}
        Opcode::HoleyFloat64Constant => {}
        Opcode::Int32Constant => {}
        Opcode::Uint32Constant => {}
        Opcode::IntPtrConstant => {}
        Opcode::RootConstant => {}
        Opcode::SmiConstant => {}
        Opcode::TaggedIndexConstant => {}
        Opcode::TrustedConstant => {}
        Opcode::ChangeInt32ToFloat64 => {}
        Opcode::ChangeInt32ToHoleyFloat64 => {}
        Opcode::ChangeIntPtrToFloat64 => {}
        Opcode::ChangeUint32ToFloat64 => {}
        Opcode::ChangeUint32ToHoleyFloat64 => {}
        Opcode::ChangeFloat64ToHoleyFloat64 => {}
        Opcode::CheckedFloat64ToInt32 => {}
        Opcode::CheckedFloat64ToUint32 => {}
        Opcode::CheckedFloat64ToSmiSizedInt32 => {}
        Opcode::CheckedHoleyFloat64ToSmiSizedInt32 => {}
        Opcode::CheckedHoleyFloat64ToInt32 => {}
        Opcode::CheckedHoleyFloat64ToUint32 => {}
        Opcode::CheckedHoleyFloat64ToFloat64 => {}
        Opcode::CheckedInt32ToUint32 => {}
        Opcode::CheckedIntPtrToInt32 => {}
        Opcode::CheckedIntPtrToUint32 => {}
        Opcode::CheckedObjectToIndex => {}
        Opcode::CheckedNumberToInt32 => {}
        Opcode::CheckedNumberToFloat64 => {}
        Opcode::CheckedSmiSizedInt32 => {}
        Opcode::CheckedSmiTagFloat64 => {}
        Opcode::CheckedSmiTagHoleyFloat64 => {}
        Opcode::CheckedSmiTagInt32 => {}
        Opcode::CheckedSmiTagIntPtr => {}
        Opcode::CheckedSmiTagUint32 => {}
        Opcode::CheckedSmiUntag => {}
        Opcode::CheckedUint32ToInt32 => {}
        Opcode::Float64ToTagged => {}
        Opcode::HoleyFloat64ToTagged => {}
        Opcode::Int32ToNumber => {}
        Opcode::IntPtrToNumber => {}
        Opcode::Uint32ToNumber => {}
        Opcode::UnsafeFloat64ToInt32 => {}
        Opcode::UnsafeHoleyFloat64ToInt32 => {}
        Opcode::UnsafeInt32ToUint32 => {}
        Opcode::UnsafeNumberToFloat64 => {}
        Opcode::UnsafeSmiTagInt32 => {}
        Opcode::UnsafeSmiTagFloat64 => {}
        Opcode::UnsafeSmiTagHoleyFloat64 => {}
        Opcode::UnsafeSmiTagIntPtr => {}
        Opcode::UnsafeSmiTagUint32 => {}
        Opcode::UnsafeSmiUntag => {}
        Opcode::Int32BitwiseAnd => {}
        Opcode::Int32BitwiseOr => {}
        Opcode::Int32BitwiseXor => {}
        Opcode::Int32ShiftLeft => {}
        Opcode::Int32ShiftRight => {}
        Opcode::Int32ShiftRightLogical => {}
        Opcode::Int32AbsWithOverflow => {}
        Opcode::Int32Add => {}
        Opcode::Int32Subtract => {}
        Opcode::Int32Multiply => {}
        Opcode::Int32MultiplyOverflownBits => {}
        Opcode::Int32Divide => {}
        Opcode::Int32Increment => {}
        Opcode::Int32Decrement => {}
        Opcode::Int32AddWithOverflow => {}
        Opcode::Int32SubtractWithOverflow => {}
        Opcode::Int32MultiplyWithOverflow => {}
        Opcode::Int32DivideWithOverflow => {}
        Opcode::Int32ModulusWithOverflow => {}
        Opcode::Int32BitwiseNot => {}
        Opcode::Int32NegateWithOverflow => {}
        Opcode::Int32IncrementWithOverflow => {}
        Opcode::Int32DecrementWithOverflow => {}
        Opcode::Int32Compare => {}
        Opcode::Int32ToBoolean => {}
        Opcode::Float64Abs => {}
        Opcode::Float64Add => {}
        Opcode::Float64SpeculateSafeAdd => {}
        Opcode::Float64Subtract => {}
        Opcode::Float64Multiply => {}
        Opcode::Float64Divide => {}
        Opcode::Float64Exponentiate => {}
        Opcode::Float64Modulus => {}
        Opcode::Float64Negate => {}
        Opcode::Float64Max => {}
        Opcode::Float64Min => {}
        Opcode::Float64RoundToFloat32 => {}
        Opcode::Float64Round => {}
        Opcode::Float64Compare => {}
        Opcode::Float64SameValue => {}
        Opcode::Float64ToBoolean => {}
        Opcode::Float64Ieee754Unary => {}
        Opcode::Float64Ieee754Binary => {}
        Opcode::Float64Sqrt => {}
        Opcode::CheckedSmiIncrement => {}
        Opcode::CheckedSmiDecrement => {}
        Opcode::GenericAdd => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericAdd>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericAdd>(),
                max_node_id,
            );
        }
        Opcode::GenericSubtract => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericSubtract>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericSubtract>(),
                max_node_id,
            );
        }
        Opcode::GenericMultiply => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericMultiply>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericMultiply>(),
                max_node_id,
            );
        }
        Opcode::GenericDivide => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericDivide>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericDivide>(),
                max_node_id,
            );
        }
        Opcode::GenericModulus => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericModulus>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericModulus>(),
                max_node_id,
            );
        }
        Opcode::GenericExponentiate => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericExponentiate>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericExponentiate>(),
                max_node_id,
            );
        }
        Opcode::GenericBitwiseAnd => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseAnd>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseAnd>(),
                max_node_id,
            );
        }
        Opcode::GenericBitwiseOr => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseOr>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseOr>(),
                max_node_id,
            );
        }
        Opcode::GenericBitwiseXor => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseXor>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseXor>(),
                max_node_id,
            );
        }
        Opcode::GenericShiftLeft => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftLeft>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftLeft>(),
                max_node_id,
            );
        }
        Opcode::GenericShiftRight => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftRight>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftRight>(),
                max_node_id,
            );
        }
        Opcode::GenericShiftRightLogical => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftRightLogical>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericShiftRightLogical>(),
                max_node_id,
            );
        }
        Opcode::GenericBitwiseNot => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseNot>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericBitwiseNot>(),
                max_node_id,
            );
        }
        Opcode::GenericNegate => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericNegate>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericNegate>(),
                max_node_id,
            );
        }
        Opcode::GenericIncrement => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericIncrement>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericIncrement>(),
                max_node_id,
            );
        }
        Opcode::GenericDecrement => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericDecrement>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericDecrement>(),
                max_node_id,
            );
        }
        Opcode::GenericEqual => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericEqual>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericEqual>(),
                max_node_id,
            );
        }
        Opcode::GenericStrictEqual => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericStrictEqual>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericStrictEqual>(),
                max_node_id,
            );
        }
        Opcode::GenericLessThan => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericLessThan>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericLessThan>(),
                max_node_id,
            );
        }
        Opcode::GenericLessThanOrEqual => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericLessThanOrEqual>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericLessThanOrEqual>(),
                max_node_id,
            );
        }
        Opcode::GenericGreaterThan => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericGreaterThan>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericGreaterThan>(),
                max_node_id,
            );
        }
        Opcode::GenericGreaterThanOrEqual => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericGreaterThanOrEqual>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<GenericGreaterThanOrEqual>(),
                max_node_id,
            );
        }
        Opcode::BigIntBinaryOperation => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<BigIntBinaryOperation>(),
                max_node_id,
            );
        }
        Opcode::BigIntCompare => {}
        Opcode::BigIntNegate => {}
        Opcode::BuiltinStringFromCharCode => {}
        Opcode::BuiltinStringPrototypeCharCodeOrCodePointAt => {}
        Opcode::CreateFastArrayElements => {}
        Opcode::NewConsString => {}
        Opcode::MapPrototypeGet => {}
        Opcode::MapPrototypeGetInt32Key => {}
        Opcode::SetPrototypeHas => {}
        Opcode::WeakMapPrototypeGet => {}
        Opcode::ObjectIsArray => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ObjectIsArray>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<ObjectIsArray>(),
                max_node_id,
            );
        }
        Opcode::ProcessWasmArgument => {}
        Opcode::Abort => {}
        Opcode::Return => {}
        Opcode::Deopt => {}
        Opcode::Throw => {
            print_lazy_deopt(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Throw>(),
                max_node_id,
            );
            print_exception_handler_point(
                os,
                Ptr::to(&mut rt::scoped(vector::new_copy(targets)).0),
                (*node).cast_mut::<Throw>(),
                max_node_id,
            );
        }
        Opcode::Switch => {}
        Opcode::BranchIfSmi => {}
        Opcode::BranchIfRootConstant => {}
        Opcode::BranchIfToBooleanTrue => {}
        Opcode::BranchIfInt32ToBooleanTrue => {}
        Opcode::BranchIfInt32BitwiseAndNonZero => {}
        Opcode::BranchIfIntPtrToBooleanTrue => {}
        Opcode::BranchIfFloat64ToBooleanTrue => {}
        Opcode::BranchIfHoleyFloat64ToBooleanTrue => {}
        Opcode::BranchIfFloat64IsHole => {}
        Opcode::BranchIfFloat64IsUndefinedOrHole => {}
        Opcode::BranchIfReferenceEqual => {}
        Opcode::BranchIfInt32Compare => {}
        Opcode::BranchIfUint32Compare => {}
        Opcode::BranchIfFloat64Compare => {}
        Opcode::BranchIfUndefinedOrNull => {}
        Opcode::BranchIfUndetectable => {}
        Opcode::BranchIfJSReceiver => {}
        Opcode::BranchIfTypedArrayBounds => {}
        Opcode::Jump => {}
        Opcode::CheckpointedJump => {}
        Opcode::JumpLoop => {}
    }
}

pub unsafe fn maybe_print_provenance(
    os: Ptr<ostream>,
    targets: Ptr<vector<Ptr<BasicBlock>, allocator<Ptr<BasicBlock>>>>,
    provenance: MaglevGraphLabellerProvenance,
    existing_provenance: MaglevGraphLabellerProvenance,
) {
    if !V8_FLAGS.maglev_print_provenance.to_value() {
        return;
    }
    let mut no_gc = DisallowGarbageCollection::new();
    // Print function every time the compilation unit changes.
    let mut needs_function_print = provenance.unit != existing_provenance.unit;
    let mut script = <Tagged<Script>>::new();
    let mut position_info = ScriptPositionInfo::new();
    let mut has_position_info = false;
    // Print position inside function every time either the position or the
    // compilation unit changes.
    if provenance.position.is_known()
        && (ne(provenance.position, existing_provenance.position) || provenance.unit != existing_provenance.unit)
    {
        script =
            cast::<Script, HeapObject, _, Tagged<Script>>(provenance.unit.shared_function_info().object().script());
        // TODO(olivf): Make this background thread safe. Script::get_position_info
        // accesses string content without a guard, which is unsafe on background
        // threads.
        let mut skip_position_info = false;
        if !provenance.unit.is_null() {
            let broker = provenance.unit.broker();
            if !broker.is_null() {
                let local_isolate = broker.local_isolate();
                if !local_isolate.is_null() && !local_isolate.is_main_thread() {
                    skip_position_info = true;
                }
            }
        }
        if !skip_position_info {
            has_position_info = script.get_position_info(
                provenance.position.script_offset(),
                position_info.p(),
                OffsetFlag::WithOffset,
            );
        }
        needs_function_print = true;
    }
    // Do the actual function + position print.
    if needs_function_print {
        if script.base.is_null() {
            script =
                cast::<Script, HeapObject, _, Tagged<Script>>(provenance.unit.shared_function_info().object().script());
        }
        {
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, targets, t, t_2, false);
        }
        if V8_FLAGS.log_colour.to_value() {
            print_str(os, c"\x1b[1;34m".p());
        }
        print_object(
            print_str(
                print_object(
                    os,
                    TaggedObject::from_tagged_impl(provenance.unit.shared_function_info().object().deref().base.base),
                ),
                c" (".p(),
            ),
            script.get_name_or_source_url(),
        );
        if has_position_info {
            print_str(print_str(os, c":".p()).shl_i32(position_info.line), c":".p()).shl_i32(position_info.column);
        } else if provenance.position.is_known() {
            print_str(os, c"@".p()).shl_i32(provenance.position.script_offset());
        }
        print_str(os, c")\n".p());
        if V8_FLAGS.log_colour.to_value() {
            print_str(os, c"\x1b[m".p());
        }
    }
    // Print current bytecode every time the offset or current compilation unit
    // (i.e. bytecode array) changes.
    if !provenance.bytecode_offset.is_none()
        && (provenance.bytecode_offset.ne(existing_provenance.bytecode_offset)
            || provenance.unit != existing_provenance.unit)
    {
        {
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, targets, t, t_2, false);
        }
        rt::object!(
            iterator = BytecodeArrayIterator::construct_with_no_gc(
                provenance.unit.bytecode().object(),
                provenance.bytecode_offset.to_int(),
                no_gc.p()
            )
        );
        if V8_FLAGS.log_colour.to_value() {
            print_str(os, c"\x1b[0;34m".p());
        }
        print_str(print___iom_t6(os, setw(4)).shl_i32(iterator.current_offset()), c" : ".p());
        iterator.print_current_bytecode_to(os);
        print_str(os, c"\n".p());
        if V8_FLAGS.log_colour.to_value() {
            print_str(os, c"\x1b[m".p());
        }
    }
}

impl MaglevPrintingVisitor {
    pub unsafe fn process(&self, phi: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        if !self.print_sweepable_dead_phis() && is_dead(phi) {
            return ProcessResult::Continue;
        }
        {
            let os = self.os;
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, self.targets.p(), t, t_2, false);
        }
        print_padded_id(
            self.os,
            self.max_node_id,
            self.has_regalloc_data(),
            phi.base.base.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c" ".p(), rt::zeroed!(allocator<i8>))).0),
            0,
        );
        print_str(self.os, c"φ".p());
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Tagged => {
                print_str(self.os, c"ᵀ".p());
            }
            ValueRepresentation::Int32 => {
                print_str(self.os, c"ᴵ".p());
            }
            ValueRepresentation::Uint32 => {
                print_str(self.os, c"ᵁ".p());
            }
            ValueRepresentation::Float64 => {
                print_str(self.os, c"ᶠ".p());
            }
            ValueRepresentation::HoleyFloat64 => {
                print_str(self.os, c"ʰᶠ".p());
            }
            ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
        if phi.input_count() == 0 {
            rt::temp!(t, string);
            print_string(print_str(self.os, c"ₑ ".p()), {
                if phi.owner().is_valid() {
                    phi.owner().to_string(t.p());
                } else {
                    *t.p().m() = string::with_value(c"VO".p(), rt::zeroed!(allocator<i8>));
                }
                t.live()
            });
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(self.os, c" ".p()), {
                        if phi.owner().is_valid() {
                            phi.owner().to_string(t.p());
                        } else {
                            *t.p().m() = string::with_value(c"VO".p(), rt::zeroed!(allocator<i8>));
                        }
                        t.live()
                    }),
                    c" (".p(),
                );
            }
            // Manually walk Phi inputs to print just the node labels, without
            // input locations (which are shown in the predecessor block's gap
            // moves).
            let mut i: i32 = 0;
            while i < phi.input_count() {
                if i > 0 {
                    print_str(self.os, c", ".p());
                }
                print_print_node_label(
                    self.os,
                    Ptr::to(&mut PrintNodeLabel::new(phi.input_mut(i).node().base.base.p())),
                );
                i += 1;
            }
            print_str(self.os, c")".p());
        }
        if self.has_regalloc_data() {
            let node_info = phi.cast::<ValueNode>().regalloc_info();
            if phi.cast::<ValueNode>().is_tagged() && !node_info.result().operand_mut().is_unallocated() {
                if phi.cast::<ValueNode>().decompresses_tagged_result() {
                    print_str(self.os, c" (decompressed)".p());
                } else {
                    print_str(self.os, c" (compressed)".p());
                }
            }
            print_instruction_operand(print_str(self.os, c" → ".p()), node_info.result().operand_mut());
            if node_info.result().operand_mut().is_allocated()
                && node_info.is_spilled()
                && node_info.spill_slot().ne(node_info.result().operand_mut())
            {
                print_str(
                    print_instruction_operand(
                        print_str(self.os, c" (spilled: ".p()),
                        Ptr::to(&mut node_info.spill_slot().base.base),
                    ),
                    c")".p(),
                );
            }
            if node_info.has_valid_live_range() {
                print_str(
                    print_str(
                        print_str(self.os, c", live range: [".p()).shl_u32(node_info.live_range().start),
                        c"-".p(),
                    )
                    .shl_u32(node_info.live_range().end),
                    c"]".p(),
                );
            }
        } else if phi.cast::<ValueNode>().unused_inputs_were_visited() {
            // This node is dead, node sweeper will remove it.
            print_str(self.os, c"🪦".p());
        } else {
            print_str(print_str(self.os, c", ".p()).shl_i32(phi.cast::<ValueNode>().use_count()), c" uses".p());
        }
        print_str(self.os, c"\n".p());
        MaglevPrintingVisitorOstream::cast(self.os_for_additional_info).set_padding(max_id_width(self.max_node_id, 2));
        ProcessResult::Continue
    }

    pub unsafe fn process_node_base(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        if node.is_control_node() {
            return self.process_control_node((*node).cast_mut::<ControlNode>(), state);
        }
        if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
            return self.process((*node).cast_mut::<Phi>(), state);
        }
        if node.is_node() {
            return self.process_node((*node).cast_mut::<Node>(), state);
        }
        unreachable!()
    }

    pub unsafe fn process_node(&self, node: Ptr<Node>, state: Ptr<ProcessingState>) -> ProcessResult {
        let provenance = *get_current_graph_labeller().get_node_provenance(node.cast());
        if !provenance.unit.is_null() {
            maybe_print_provenance(
                self.os,
                Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
                provenance,
                self.existing_provenance,
            );
            self.m().existing_provenance = provenance;
        }
        maybe_print_eager_deopt(
            self.os,
            Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
            node.cast(),
            self.max_node_id as i32,
        );
        {
            let os = self.os;
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, self.targets.p(), t, t_2, false);
        }
        print_padded_id(
            self.os,
            self.max_node_id,
            self.has_regalloc_data(),
            node.cast(),
            Ptr::to(&mut rt::scoped(string::with_value(c" ".p(), rt::zeroed!(allocator<i8>))).0),
            0,
        );
        if node.properties().is_call() {
            print_str(self.os, c"🐢 ".p());
        }
        let line: i32 = if !self.counting_stream.is_null() { self.counting_stream.current_line() } else { -1 };
        print_str(
            print_print_node(self.os, Ptr::to(&mut PrintNode::new(node.cast(), self.has_regalloc_data(), false))),
            c"\n".p(),
        );
        if !self.counting_stream.is_null() {
            get_current_graph_labeller().set_node_line_number(node.cast(), line);
        }
        MaglevPrintingVisitorOstream::cast(self.os_for_additional_info).set_padding(max_id_width(self.max_node_id, 2));
        maybe_print_lazy_deopt_or_exception_handler(
            self.os,
            Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
            node.cast(),
            self.max_node_id as i32,
        );
        ProcessResult::Continue
    }

    pub unsafe fn process_control_node(
        &self,
        control_node: Ptr<ControlNode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let provenance = *get_current_graph_labeller().get_node_provenance(control_node.cast());
        if !provenance.unit.is_null() {
            maybe_print_provenance(
                self.os,
                Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
                provenance,
                self.existing_provenance,
            );
            self.m().existing_provenance = provenance;
        }
        maybe_print_eager_deopt(
            self.os,
            Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
            control_node.cast(),
            self.max_node_id as i32,
        );
        let mut has_fallthrough = false;
        if control_node.is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>() {
            let target = (*control_node).cast_mut::<JumpLoop>().target();
            {
                rt::temp!(t, SetUsizeAllocator);
                let mut t_3 = rt::room!([Ptr<BasicBlock>; 1]);
                let os = self.os;
                t.p().construct();
                let a = t.live();
                rt::object!(
                    t_2 = SetBasicBlock::construct_with_il(
                        initializer_list::<Ptr<BasicBlock>>::of({
                            t_3 = [target];
                            t_3.p().raw()
                        }),
                        rt::zeroed!(less<Ptr<BasicBlock>>)
                    )
                );
                print_vertical_arrows(os, self.targets.p(), a, t_2, true);
            }
            print_str(self.os, c"◄─".p());
            print_padded_id(
                self.os,
                self.max_node_id,
                self.has_regalloc_data(),
                control_node.cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"─".p(), rt::zeroed!(allocator<i8>))).0),
                -2,
            );
            replace(self.targets.begin_mut(), self.targets.end_mut(), target.p(), Ptr::to(&mut Ptr::null()));
        } else if control_node.is_unconditional_control_node() {
            let target = (*control_node).cast_mut::<UnconditionalControlNode>().target();
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            has_fallthrough |=
                !add_target_if_not_next(self.targets.p(), target, state.next_block(), arrows_starting_here);
            {
                let os = self.os;
                rt::object!(t = SetUsizeAllocator::construct_copy_usize(arrows_starting_here));
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, self.targets.p(), t, t_2, false);
            }
            print_padded_id(
                self.os,
                self.max_node_id,
                self.has_regalloc_data(),
                control_node.cast(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        if has_fallthrough { c" ".p() } else { c"─".p() },
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                0,
            );
        } else if control_node.is_branch_control_node() {
            let true_target = (*control_node).cast_mut::<BranchControlNode>().if_true();
            let false_target = (*control_node).cast_mut::<BranchControlNode>().if_false();
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            has_fallthrough |=
                !add_target_if_not_next(self.targets.p(), false_target, state.next_block(), arrows_starting_here);
            has_fallthrough |=
                !add_target_if_not_next(self.targets.p(), true_target, state.next_block(), arrows_starting_here);
            {
                let os = self.os;
                rt::object!(t = SetUsizeAllocator::construct_copy_usize(arrows_starting_here));
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, self.targets.p(), t, t_2, false);
            }
            print_padded_id(
                self.os,
                self.max_node_id,
                self.has_regalloc_data(),
                control_node.cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"─".p(), rt::zeroed!(allocator<i8>))).0),
                0,
            );
        } else if control_node.is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>() {
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            let mut i: i32 = 0;
            while i < (*control_node).cast_mut::<Switch>().size() {
                let target = (*control_node).cast_mut::<Switch>().targets().offset(i as isize);
                has_fallthrough |= !add_target_if_not_next(
                    self.targets.p(),
                    target.block_ptr(),
                    state.next_block(),
                    arrows_starting_here,
                );
                i += 1;
            }
            if (*control_node).cast_mut::<Switch>().has_fallthrough() {
                let fallthrough_target = (*control_node).cast_mut::<Switch>().fallthrough();
                has_fallthrough |= !add_target_if_not_next(
                    self.targets.p(),
                    fallthrough_target,
                    state.next_block(),
                    arrows_starting_here,
                );
            }
            {
                let os = self.os;
                rt::object!(t = SetUsizeAllocator::construct_copy_usize(arrows_starting_here));
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, self.targets.p(), t, t_2, false);
            }
            print_padded_id(
                self.os,
                self.max_node_id,
                self.has_regalloc_data(),
                control_node.cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"─".p(), rt::zeroed!(allocator<i8>))).0),
                0,
            );
        } else {
            {
                let os = self.os;
                rt::object!(t = SetUsizeAllocator::construct());
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, self.targets.p(), t, t_2, false);
            }
            print_padded_id(
                self.os,
                self.max_node_id,
                self.has_regalloc_data(),
                control_node.cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c" ".p(), rt::zeroed!(allocator<i8>))).0),
                0,
            );
        }
        let line: i32 = if !self.counting_stream.is_null() { self.counting_stream.current_line() } else { -1 };
        print_str(
            print_print_node(
                self.os,
                Ptr::to(&mut PrintNode::new(control_node.cast(), self.has_regalloc_data(), false)),
            ),
            c"\n".p(),
        );
        if !self.counting_stream.is_null() {
            get_current_graph_labeller().set_node_line_number(control_node.cast(), line);
        }
        let mut printed_phis = false;
        if control_node.is_unconditional_control_node() {
            let target = (*control_node).cast_mut::<UnconditionalControlNode>().target();
            if target.has_phi() {
                printed_phis = true;
                {
                    let os = self.os;
                    rt::object!(t = SetUsizeAllocator::construct());
                    rt::object!(t_2 = SetBasicBlock::construct());
                    print_vertical_arrows(os, self.targets.p(), t, t_2, false);
                }
                print_padding_u32(self.os, self.max_node_id, -1);
                print_str(self.os, if has_fallthrough { c"│".p() } else { c" ".p() });
                print_str(self.os, c"  with gap moves:\n".p());
                let mut pid = state.block().predecessor_id();
                let range = target.phis();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while !begin.eq(end) {
                    'next: {
                        let phi = *begin.deref();
                        if !self.print_sweepable_dead_phis() && is_dead(phi) {
                            break 'next;
                        }
                        {
                            let os = self.os;
                            rt::object!(t = SetUsizeAllocator::construct());
                            rt::object!(t_2 = SetBasicBlock::construct());
                            print_vertical_arrows(os, self.targets.p(), t, t_2, false);
                        }
                        print_padding_u32(self.os, self.max_node_id, -1);
                        print_str(self.os, if has_fallthrough { c"│".p() } else { c" ".p() });
                        print_str(self.os, c"    - ".p());
                        get_current_graph_labeller().print_input(
                            self.os,
                            ConstInput::new(phi.input_mut(pid)),
                            self.has_regalloc_data(),
                        );
                        print_str(
                            print_str(self.os, c" → ".p())
                                .shl_i32(get_current_graph_labeller().node_id(phi.base.base.p())),
                            c": φ".p(),
                        );
                        match phi.cast::<ValueNode>().value_representation() {
                            ValueRepresentation::Tagged => {
                                print_str(self.os, c"ᵀ".p());
                            }
                            ValueRepresentation::Int32 => {
                                print_str(self.os, c"ᴵ".p());
                            }
                            ValueRepresentation::Uint32 => {
                                print_str(self.os, c"ᵁ".p());
                            }
                            ValueRepresentation::Float64 => {
                                print_str(self.os, c"ᶠ".p());
                            }
                            ValueRepresentation::HoleyFloat64 => {
                                print_str(self.os, c"ʰᶠ".p());
                            }
                            ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                                unreachable!();
                            }
                        }
                        {
                            rt::temp!(t, string);
                            print_string(print_str(self.os, c" ".p()), {
                                if phi.owner().is_valid() {
                                    phi.owner().to_string(t.p());
                                } else {
                                    *t.p().m() = string::with_value(c"VO".p(), rt::zeroed!(allocator<i8>));
                                }
                                t.live()
                            });
                        }
                        if self.has_regalloc_data() {
                            print_instruction_operand(print_str(self.os, c" ".p()), phi.result().operand_mut());
                        }
                        print_str(self.os, c"\n".p());
                    }
                    begin.inc();
                }
                if target.state().has_register_state() {
                    {
                        let os = self.os;
                        rt::object!(t = SetUsizeAllocator::construct());
                        rt::object!(t_2 = SetBasicBlock::construct());
                        print_vertical_arrows(os, self.targets.p(), t, t_2, false);
                    }
                    print_padding_u32(self.os, self.max_node_id, -1);
                    print_str(self.os, if has_fallthrough { c"│".p() } else { c" ".p() });
                    print_str(self.os, c"  with register merges:\n".p());
                    let mut print_register_merges =
                        ProcessClosure { pid: pid.p(), this_: self.p(), has_fallthrough: has_fallthrough.p() };
                    target
                        .state()
                        .register_state()
                        .for_each_general_register_process_closure(print_register_merges.p());
                    target.state().register_state().for_each_double_register_process_closure(print_register_merges.p());
                }
            }
        }
        maybe_print_lazy_deopt_or_exception_handler(
            self.os,
            Ptr::to(&mut rt::scoped(vector::new_copy(self.targets.p())).0),
            control_node.cast(),
            self.max_node_id as i32,
        );
        {
            let os = self.os;
            rt::object!(t = SetUsizeAllocator::construct());
            rt::object!(t_2 = SetBasicBlock::construct());
            print_vertical_arrows(os, self.targets.p(), t, t_2, false);
        }
        if has_fallthrough {
            print_padding_u32(self.os, self.max_node_id, -1);
            if printed_phis {
                print_str(self.os, c"▼".p());
            } else {
                print_str(self.os, c"↓".p());
            }
        }
        print_str(self.os, c"\n".p());
        // TODO(leszeks): Allow MaglevPrintingVisitorOstream to print the arrowhead
        // so that it overlaps the fallthrough arrow.
        MaglevPrintingVisitorOstream::cast(self.os_for_additional_info).set_padding(max_id_width(self.max_node_id, 2));
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessClosure {
    pub pid: Ptr<i32>,
    pub this_: Ptr<MaglevPrintingVisitor>,
    pub has_fallthrough: Ptr<bool>,
}

impl ProcessClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(&self, reg: reg_auto, state: RegisterState)
    where
        Ptr<ostream>: OpShl<reg_auto>,
    {
        let mut node = Ptr::<ValueNode>::null();
        let mut merge = Ptr::<RegisterMerge>::null();
        if load_merge_state_value_node(state, node.p(), merge.p()) {
            let source = *merge.operand(*self.pid as usize);
            {
                let os = self.this_.os;
                let targets = self.this_.targets.p();
                rt::object!(t = SetUsizeAllocator::construct());
                rt::object!(t_2 = SetBasicBlock::construct());
                print_vertical_arrows(os, targets, t, t_2, false);
            }
            print_padding_u32(self.this_.os, self.this_.max_node_id, -1);
            print_str(self.this_.os, if *self.has_fallthrough { c"│".p() } else { c" ".p() });
            print_str(
                <Ptr<ostream> as OpShl<reg_auto>>::op_shl(
                    print_str(
                        print_instruction_operand(print_str(self.this_.os, c"    - ".p()), source.p()),
                        c" → ".p(),
                    ),
                    reg,
                ),
                c"\n".p(),
            );
        }
    }
}

pub trait OpShl<RegType>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, reg: RegType) -> Ptr<ostream>;
}

pub unsafe fn print_graph(os: Ptr<ostream>, graph: Ptr<Graph>, phase: MaglevPhase) {
    rt::object!(counting_stream = LineCountingStream::construct(os));
    rt::object!(printer = GraphProcessor::<MaglevPrintingVisitor>::construct(counting_stream, graph, phase));
    printer.process_graph(graph);
}

pub unsafe fn print_graph_to_file(graph: Ptr<Graph>, phase: MaglevPhase) {
    rt::scoped!(string, func_name = string::new_copy(graph.compilation_info().function_name()));
    rt::object!(string, mut filename = get_maglev_graph_filename(func_name.p(), graph.compilation_info().optimization_id()));
    rt::object!(file = ofstream::construct_with_string(filename.p(), ios_base::OUT));
    if file.is_open() {
        print_graph(file.cast(), graph, phase);
    } else {
        print_str(
            print_string(print_str(cout.p(), c"Warning: Failed to open file ".p()), filename.p()),
            c" for GDB JIT".p(),
        )
        .shl(Some(endl_plain));
    }
}

impl PrintNode {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        self.node.print_with_os(os, self.has_regalloc_data, self.skip_targets);
    }
}

impl PrintNodeLabel {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        get_current_graph_labeller().print_node_label(os, self.node, false);
    }
}

impl BasicBlock {
    /// For GDB: Print any basic block with `print bb->print()`.
    pub unsafe fn print(&self) {
        print_str(cout.p(), c"Block".p());
        if self.is_loop() {
            if self.state().is_loop_with_peeled_iteration() {
                print_str(cout.p(), c" (peeled loop)".p());
            } else if self.has_state() && self.state().is_resumable_loop() {
                print_str(cout.p(), c" (resumable loop)".p());
            } else {
                print_str(cout.p(), c" (loop header)".p());
            }
        } else if self.is_exception_handler_block() {
            print_str(cout.p(), c" (exception handler)".p());
        }
        print_str(cout.p(), c"\n".p());
        for node in rt::values(self.nodes.begin(), self.nodes.end()) {
            node.print();
        }
        if !self.control_node.is_null() {
            self.control_node.print();
        } else {
            print_str(cout.p(), c" (missing control node)\n".p());
        }
    }
}
