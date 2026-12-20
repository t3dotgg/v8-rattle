// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-printer.cc, src/maglev/maglev-graph-printer.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::cout;
use crate::lib::fstream::basic_ofstream;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, print_i8, setfill, setw};
use crate::lib::ios::{BasicIosVtable, basic_ios, fpos, ios_base, ios_base_seekdir};
use crate::lib::locale_dir::locale;
use crate::lib::memory::{AllocatorBasicBlockPtrTreeNode, UniquePtrOstream, allocator};
use crate::lib::ostream::{BasicOstreamVtable, basic_ostream, print_str, print_string};
use crate::lib::set::{
    SetBasicBlock, SetPropertyKey, SetUsizeAllocator, SetValueNodePtrTupleZoneAllocator, SetValueNodePtrZoneAllocator,
};
use crate::lib::streambuf::{BasicStreambufVtable, basic_streambuf};
use crate::lib::string::basic_string;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::vector::VectorBasicBlockPtrAllocator_2;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::base::pointer_with_payload::PointerWithPayloadVoidRegisterStateFlags;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::register_base::print_register;
use crate::src::codegen::source_position::ne;
use crate::src::codegen::x64::register_x64::RegisterName;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::compiler::backend::instruction::{InstructionOperand, print_instruction_operand};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, SharedFunctionInfoRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::turbolev_graph_builder::{Call, Call_2};
use crate::src::copies::lib::algorithm::replace;
use crate::src::copies::lib::math::log10;
use crate::src::copies::lib::ostream::endl;
use crate::src::diagnostics::gdb_jit::get_maglev_graph_filename;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{
    MaglevGraphLabeller, MaglevGraphLabellerProvenance, PrintNode, PrintNodeLabel, get_current_graph_labeller,
    print_print_node, print_print_node_label,
};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_interpreter_frame_state::{
    CompactInterpreterFrameState, LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
    MergePointRegisterState,
};
use crate::src::maglev::maglev_ir::{
    BasicBlockRef, BigIntBinaryOperation, BranchControlNode, BuiltinContinuationDeoptFrame, CallBuiltin,
    CallForwardVarargs, CallKnownApiFunction, CallKnownBuiltin, CallKnownJSFunction, CallRuntime, CallSelf,
    CallWithArrayLike, CallWithSpread, CheckDerivedConstructResult, ConstInput, Construct, ConstructForwardVarargs,
    ConstructInvokeStubDeoptFrame, ConstructWithSpread, ControlNode, CreateArrayLiteral, CreateFunctionContext,
    CreateObjectLiteral, CreateRegExpLiteral, CreateShallowArrayLiteral, CreateShallowObjectLiteral,
    DefineKeyedOwnGeneric, DefineNamedOwnGeneric, DeleteProperty, DeoptFrame, DeoptInfo, ExceptionHandlerInfo,
    FastCreateClosure, Field, FieldType, Float64ToString, ForEachSlotIterationMode, ForInNext, FrameType,
    FunctionEntryStackCheck, GenericAdd, GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor,
    GenericDecrement, GenericDivide, GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual,
    GenericIncrement, GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate,
    GenericShiftLeft, GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract, GetIterator,
    GetKeyedGeneric, GetTemplateObject, HandleNoHeapWritesInterrupt, HasInPrototypeChain, InlinedAllocation,
    InlinedArgumentsDeoptFrame, Int32ToString, InterpretedDeoptFrame, JumpLoop, LazyDeoptInfo, LoadDictionaryField,
    LoadGlobal, LoadNamedFromSuperGeneric, LoadNamedGeneric, Node, NodeBase, NumberToString, ObjectIsArray, Opcode,
    Phi, ReduceInterruptBudgetForLoop, SetKeyedGeneric, SetNamedGeneric, SmiToString, StoreContextSlotWithWriteBarrier,
    StoreGlobal, StoreInArrayLiteralGeneric, StringConcat, StringEqual, StringLocaleCompareIntl, Switch,
    TestInstanceOf, Throw, ThrowIfNotCallable, ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToName, ToNumberOrNumeric, ToObject, ToString,
    UnconditionalControlNode, ValueNode, ValueRepresentation, VirtualObject, VirtualObjectListIterator, is_dead,
};
use crate::src::maglev::maglev_phase::MaglevPhase;
use crate::src::maglev::maglev_regalloc_data::{RegisterMerge, load_merge_state_value_node};
use crate::src::maglev::maglev_regalloc_node_info::{INVALID_NODE_ID, InputLocation, RegallocValueNodeInfo, ValueLocation};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::print_object;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::utils::utils::print_bytecode_offset;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitor {
    pub os: *mut basic_ostream,
    pub counting_stream: *mut LineCountingStream,
    pub os_for_additional_info: UniquePtrOstream,
    pub loop_headers: SetBasicBlock,
    pub targets: VectorBasicBlockPtrAllocator_2,
    pub max_node_id: u32,
    pub existing_provenance: MaglevGraphLabellerProvenance,
    pub phase: MaglevPhase,
    pub is_maglev: bool,
}

impl MaglevPrintingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorBasicBlockPtrAllocator_2::destroy(&raw mut (*this).targets);
        SetBasicBlock::destroy(&raw mut (*this).loop_headers);
        UniquePtrOstream::destroy::<(), (), ()>(&raw mut (*this).os_for_additional_info);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MaglevPrintingVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MaglevPrintingVisitor::destroy(this) }
}

impl MaglevPrintingVisitor {
    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn os(this: *mut Self) -> *mut basic_ostream { (*this).os_for_additional_info.deref() }

    #[inline]
    pub unsafe fn has_regalloc_data(this: *const Self) -> bool {
        (*this).is_maglev && (*this).phase as i32 >= MaglevPhase::AnyUseMarking as i32
    }

    #[inline]
    pub unsafe fn print_sweepable_dead_phis(this: *const Self) -> bool {
        // The AnyUseMarking processor can keep phis in the graph but remove their
        // backedge, which leads to DCHECK failures when trying to print regalloc
        // data for the removed backedge when displaying phi gap moves. We thus use
        // the avoid printing regalloc data for dead phis' inputs after this phase.
        if !(*this).is_maglev {
            // Turbolev never has Maglev regalloc, so no issues there.
            return true;
        }
        // The regalloc data can be incomplete only after AnyUseMarking.
        !matches!((*this).phase, MaglevPhase::AnyUseMarking)
    }
}

pub unsafe fn int_width(val: i32) -> i32 {
    if val == -1 {
        return 2;
    }
    rt::f64_to_i32(rt::math::ceil(log10(val.wrapping_add(1))))
}

pub unsafe fn max_id_width(max_node_id: u32, padding_adjustement: i32) -> i32 {
    let mut max_width = int_width(MaglevGraphLabeller::max_node_id(get_current_graph_labeller()));
    if max_node_id != INVALID_NODE_ID {
        max_width = max_width.wrapping_add(int_width(max_node_id as i32).wrapping_add(1));
    }
    max_width.wrapping_add(2).wrapping_add(padding_adjustement)
}

pub unsafe fn print_padded_id(
    os: *mut basic_ostream,
    max_node_id: u32,
    has_regalloc_data: bool,
    node: *mut NodeBase,
    padding: *mut basic_string<i8>,
    padding_adjustement: i32,
) {
    let id = MaglevGraphLabeller::node_id(get_current_graph_labeller(), node);
    let id_width = int_width(id);
    let other_id_width: i32 = if has_regalloc_data && NodeBase::has_id(node) {
        1i32.wrapping_add(int_width(NodeBase::id(node) as i32))
    } else {
        0
    };
    let max_width = max_id_width(max_node_id, padding_adjustement);
    let padding_width = max_width.wrapping_sub(id_width).wrapping_sub(other_id_width).max(0);
    for _ in 0..padding_width {
        print_string(os, padding);
    }
    if (*V8_FLAGS.p()).log_colour.to_bool() {
        print_str(os, c"\x1b[0m".as_ptr());
    }
    if has_regalloc_data && NodeBase::has_id(node) {
        print_str(basic_ostream::shl_u32(os, NodeBase::id(node)), c"/".as_ptr());
    }
    print_str(
        basic_ostream::shl_i32(os, MaglevGraphLabeller::node_id(get_current_graph_labeller(), node)),
        c": ".as_ptr(),
    );
}

pub unsafe fn print_padding(os: *mut basic_ostream, size: i32) {
    print_str(print___iom_t6(print_i8(os, setfill(b' ' as i8)), setw(size)), rt::EMPTY.as_ptr());
}

pub unsafe fn print_padding_u32(os: *mut basic_ostream, max_node_id: u32, padding_adjustement: i32) {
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
    pub unsafe fn connect(this: *mut Self, loc: ConnectionLocation) { (*this).connected |= loc as u8; }

    #[inline]
    pub unsafe fn add_horizontal(this: *mut Self) {
        Self::connect(this, LEFT);
        Self::connect(this, RIGHT);
    }

    #[inline]
    pub unsafe fn add_vertical(this: *mut Self) {
        Self::connect(this, TOP);
        Self::connect(this, BOTTOM);
    }

    #[inline]
    pub unsafe fn to_string(self) -> *const i8 {
        match self.connected as ConnectionLocation {
            0 => return c" ".as_ptr(),
            TOP => return c"╵".as_ptr(),
            LEFT => return c"╴".as_ptr(),
            RIGHT => return c"╶".as_ptr(),
            BOTTOM => return c"╷".as_ptr(),
            3 => return c"╯".as_ptr(),
            5 => return c"╰".as_ptr(),
            10 => return c"╮".as_ptr(),
            12 => return c"╭".as_ptr(),
            9 => return c"│".as_ptr(),
            6 => return c"─".as_ptr(),
            11 => return c"┤".as_ptr(),
            13 => return c"├".as_ptr(),
            7 => return c"┴".as_ptr(),
            14 => return c"┬".as_ptr(),
            15 => return c"┼".as_ptr(),
            _ => {}
        }
        unreachable!()
    }
}

pub unsafe fn print_connection(os: *mut basic_ostream, c: Connection) -> *mut basic_ostream {
    print_str(os, c.to_string())
}

/// Print the vertical parts of connection arrows, optionally connecting arrows
/// that were only first created on this line (passed in "arrows_starting_here")
/// and should therefore connect rightwards instead of upwards.
pub unsafe fn print_vertical_arrows(
    os: *mut basic_ostream,
    targets: *const VectorBasicBlockPtrAllocator_2,
    arrows_starting_here: *mut SetUsizeAllocator,
    targets_starting_here: *mut SetBasicBlock,
    is_loop: bool,
) {
    let mut saw_start = false;
    let mut line_color: i32 = -1;
    let mut current_color: i32 = -1;
    let mut i: usize = 0;
    while i < VectorBasicBlockPtrAllocator_2::size(targets) {
        let mut desired_color = line_color;
        let mut c = Connection::new();
        if saw_start {
            Connection::add_horizontal(&raw mut c);
        }
        if ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(
            SetUsizeAllocator::find::<__tree_node<usize, usize>, (), ()>(arrows_starting_here, &raw const i),
            SetUsizeAllocator::end(arrows_starting_here),
        ) || ne_tree_const_iterator::<*mut BasicBlock, __tree_node<*mut BasicBlock, *mut BasicBlock>>(
            SetBasicBlock::find::<__tree_node<*mut BasicBlock, *mut BasicBlock>, (), ()>(
                targets_starting_here,
                VectorBasicBlockPtrAllocator_2::index_const(targets, i),
            ),
            SetBasicBlock::end(targets_starting_here),
        ) {
            desired_color = (i % 6 + 1) as i32;
            line_color = desired_color;
            Connection::connect(&raw mut c, RIGHT);
            Connection::connect(&raw mut c, if is_loop { TOP } else { BOTTOM });
            saw_start = true;
        }
        // Only add the vertical connection if there was no other connection.
        if c.connected == 0 && !(*VectorBasicBlockPtrAllocator_2::index_const(targets, i)).is_null() {
            desired_color = (i % 6 + 1) as i32;
            Connection::add_vertical(&raw mut c);
        }
        if (*V8_FLAGS.p()).log_colour.to_bool() && desired_color != current_color && desired_color != -1 {
            print_str(basic_ostream::shl_i32(print_str(os, c"\x1b[0;3".as_ptr()), desired_color), c"m".as_ptr());
            current_color = desired_color;
        }
        print_connection(os, c);
        i = i.wrapping_add(1);
    }
    // If there are no arrows starting here, clear the color. Otherwise,
    // print_padded_id will clear it.
    if (*V8_FLAGS.p()).log_colour.to_bool()
        && SetUsizeAllocator::empty(arrows_starting_here)
        && SetBasicBlock::empty(targets_starting_here)
    {
        print_str(os, c"\x1b[0m".as_ptr());
    }
}

/// Add a target to the target list in the first non-null position from the end.
/// This might have to extend the target list if there is no free spot.
pub unsafe fn add_target(targets: *mut VectorBasicBlockPtrAllocator_2, target: *mut BasicBlock) -> usize {
    if VectorBasicBlockPtrAllocator_2::size(targets) == 0 || !(*VectorBasicBlockPtrAllocator_2::back(targets)).is_null()
    {
        VectorBasicBlockPtrAllocator_2::push_back(targets, target);
        return VectorBasicBlockPtrAllocator_2::size(targets).wrapping_sub(1);
    }
    let mut i = VectorBasicBlockPtrAllocator_2::size(targets);
    while i > 0 {
        if !(*VectorBasicBlockPtrAllocator_2::index(targets, i - 1)).is_null() {
            break;
        }
        i -= 1;
    }
    *VectorBasicBlockPtrAllocator_2::index(targets, i) = target;
    i
}

/// If the target is not a fallthrough, add i to the target list in the first
/// non-null position from the end. This might have to extend the target list if
/// there is no free spot. Returns true if it was added, false if it was a
/// fallthrough.
pub unsafe fn add_target_if_not_next(
    targets: *mut VectorBasicBlockPtrAllocator_2,
    target: *mut BasicBlock,
    next_block: *mut BasicBlock,
    arrows_starting_here: *mut SetUsizeAllocator,
) -> bool {
    if next_block == target {
        return false;
    }
    let index = add_target(targets, target);
    if !arrows_starting_here.is_null() {
        SetUsizeAllocator::insert_2(arrows_starting_here, &raw const index);
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstream {
    pub vptr: *const rt::Table,
    pub base_basic_streambuf: basic_streambuf,
    pub os: *mut basic_ostream,
    pub targets: *mut VectorBasicBlockPtrAllocator_2,
    pub padding_size: i32,
    pub previous_was_new_line: bool,
    pub base_basic_ios: basic_ios,
}

impl MaglevPrintingVisitorOstream {
    #[inline]
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, targets: *mut VectorBasicBlockPtrAllocator_2) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base_basic_ios)) as *mut basic_ios);
        Self::construct_base(this, MAGLEV_PRINTING_VISITOR_OSTREAM_VTT.p() as *const *const rt::Table, os, targets);
    }

    #[inline]
    pub unsafe fn construct_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        os: *mut basic_ostream,
        targets: *mut VectorBasicBlockPtrAllocator_2,
    ) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_basic_streambuf.vptr =
            &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE.0.1.slots as *const rt::Table;
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).base_basic_streambuf,
        );
        basic_streambuf::construct(&raw mut (*this).base_basic_streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_basic_streambuf.vptr =
            &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE.0.1.slots as *const rt::Table;
        (*this).os = os;
        (*this).targets = targets;
        (*this).padding_size = 0;
        (*this).previous_was_new_line = true;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, MAGLEV_PRINTING_VISITOR_OSTREAM_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base_basic_ios)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        basic_streambuf::destroy(&raw mut (*this).base_basic_streambuf);
        basic_ostream::destroy_base(this as *mut basic_ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn cast(os: UniquePtrOstream) -> *mut Self { os.get() as *mut Self }

    #[inline]
    pub unsafe fn set_padding(this: *mut Self, padding_size: i32) { (*this).padding_size = padding_size; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorOstreamVtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub delete: unsafe extern "C" fn(*mut MaglevPrintingVisitorOstream),
    pub overflow: unsafe fn(*mut MaglevPrintingVisitorOstream, i32) -> i32,
}

unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy(p0: *mut MaglevPrintingVisitorOstream) {
    MaglevPrintingVisitorOstream::destroy(p0)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete(p0: *mut MaglevPrintingVisitorOstream) {
    MaglevPrintingVisitorOstream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy_2(p0: *mut basic_streambuf) {
    MaglevPrintingVisitorOstream::destroy(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
            as *mut MaglevPrintingVisitorOstream,
    )
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete_2(p0: *mut basic_streambuf) {
    MaglevPrintingVisitorOstream::destroy(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
            as *mut MaglevPrintingVisitorOstream,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf)) as *mut rt::c_void
    );
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_imbue(p0: *mut basic_streambuf, p1: *const locale) {
    basic_streambuf::imbue(p0, p1)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_setbuf(
    p0: *mut basic_streambuf,
    p1: *mut i8,
    p2: isize,
) -> *mut basic_streambuf {
    basic_streambuf::setbuf(p0, p1, p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_seekoff(
    p0: *mut basic_streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> fpos {
    basic_streambuf::seekoff(p0, p1, p2, p3)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_seekpos(
    p0: *mut basic_streambuf,
    p1: fpos,
    p2: u32,
) -> fpos {
    basic_streambuf::seekpos(p0, p1, p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_sync(p0: *mut basic_streambuf) -> i32 {
    basic_streambuf::sync(p0)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_showmanyc(p0: *mut basic_streambuf) -> isize {
    basic_streambuf::showmanyc(p0)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_xsgetn(
    p0: *mut basic_streambuf,
    p1: *mut i8,
    p2: isize,
) -> isize {
    basic_streambuf::xsgetn(p0, p1, p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_underflow(p0: *mut basic_streambuf) -> i32 {
    basic_streambuf::underflow(p0)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_uflow(p0: *mut basic_streambuf) -> i32 {
    basic_streambuf::uflow(p0)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_pbackfail(p0: *mut basic_streambuf, p1: i32) -> i32 {
    basic_streambuf::pbackfail(p0, p1)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_xsputn(
    p0: *mut basic_streambuf,
    p1: *const i8,
    p2: isize,
) -> isize {
    basic_streambuf::xsputn(p0, p1, p2)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_overflow(p0: *mut basic_streambuf, p1: i32) -> i32 {
    MaglevPrintingVisitorOstream::overflow(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf))
            as *mut MaglevPrintingVisitorOstream,
        p1,
    )
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_destroy_3(p0: *mut basic_ios) {
    MaglevPrintingVisitorOstream::destroy((p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios))
        as *mut MaglevPrintingVisitorOstream)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtable_delete_3(p0: *mut basic_ios) {
    MaglevPrintingVisitorOstream::destroy(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios))
            as *mut MaglevPrintingVisitorOstream,
    );
    rt::operator_delete(
        (p0 as *mut u8).sub(offset_of!(MaglevPrintingVisitorOstream, base_basic_ios)) as *mut rt::c_void
    );
}
pub static MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE: rt::Const<(
    rt::VTableOf<MaglevPrintingVisitorOstreamVtable, 1>,
    rt::VTable<BasicStreambufVtable>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(MaglevPrintingVisitorOstream, base_basic_ios) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevPrintingVisitorOstreamVtable {
            destroy: maglev_printing_visitor_ostream_vtable_destroy,
            delete: maglev_printing_visitor_ostream_vtable_delete,
            overflow: MaglevPrintingVisitorOstream::overflow,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MaglevPrintingVisitorOstream, base_basic_streambuf) as isize),
        type_info: std::ptr::null(),
        slots: BasicStreambufVtable {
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
        type_info: std::ptr::null(),
        slots: BasicIosVtable {
            destroy: maglev_printing_visitor_ostream_vtable_destroy_3,
            delete: maglev_printing_visitor_ostream_vtable_delete_3,
        },
    },
));

unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_destroy(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_delete(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(96) as *mut basic_ostream)
}
unsafe extern "C" fn maglev_printing_visitor_ostream_vtt_delete_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(96) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(96) as *mut rt::c_void);
}
static MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<BasicOstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [96],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOstreamVtable {
            destroy: maglev_printing_visitor_ostream_vtt_destroy,
            delete: maglev_printing_visitor_ostream_vtt_delete,
        },
    },
    rt::VTableOf {
        offsets: [-96],
        offset_to_top: -96,
        type_info: std::ptr::null(),
        slots: BasicIosVtable {
            destroy: maglev_printing_visitor_ostream_vtt_destroy_2,
            delete: maglev_printing_visitor_ostream_vtt_delete_2,
        },
    },
));
pub static MAGLEV_PRINTING_VISITOR_OSTREAM_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE.0.0.slots as *const rt::Table,
    &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MAGLEV_PRINTING_VISITOR_OSTREAM_VTABLE.0.2.slots as *const rt::Table,
]);

impl MaglevPrintingVisitorOstream {
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if (*this).previous_was_new_line {
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    (*this).targets,
                    {
                        SetUsizeAllocator::construct(t.p());
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            print_padding((*this).os, (*this).padding_size);
        }
        basic_streambuf::sputc(
            basic_ios::rdbuf(rt::virtual_base_const::<basic_ostream, basic_ios>((*this).os, -3)),
            c as i8,
        );
        (*this).previous_was_new_line = c == b'\n' as i32;
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineCountingStream {
    pub vptr: *const rt::Table,
    pub base_basic_streambuf: basic_streambuf,
    pub os: *mut basic_ostream,
    pub current_line: i32,
    pub base_basic_ios: basic_ios,
}

impl LineCountingStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, LINE_COUNTING_STREAM_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base_basic_ios)) as *mut basic_ios);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        basic_streambuf::destroy(&raw mut (*this).base_basic_streambuf);
        basic_ostream::destroy_base(this as *mut basic_ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base_basic_ios)) as *mut basic_ios);
        Self::construct_base(this, LINE_COUNTING_STREAM_VTT.p() as *const *const rt::Table, os);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, os: *mut basic_ostream) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_basic_streambuf.vptr = &raw const LINE_COUNTING_STREAM_VTABLE.0.1.slots as *const rt::Table;
        basic_ostream::construct_base_with_sb(
            this as *mut basic_ostream,
            vtt.add(1),
            &raw mut (*this).base_basic_streambuf,
        );
        basic_streambuf::construct(&raw mut (*this).base_basic_streambuf);
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).base_basic_streambuf.vptr = &raw const LINE_COUNTING_STREAM_VTABLE.0.1.slots as *const rt::Table;
        (*this).os = os;
        (*this).current_line = 1;
    }

    #[inline]
    pub unsafe fn current_line(this: *const Self) -> i32 { (*this).current_line }

    #[inline]
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        if c == -1 {
            return c;
        }
        if c == b'\n' as i32 {
            (*this).current_line = (*this).current_line.wrapping_add(1);
        }
        basic_streambuf::sputc(
            basic_ios::rdbuf(rt::virtual_base_const::<basic_ostream, basic_ios>((*this).os, -3)),
            c as i8,
        );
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
    unsafe fn destroy(this: *mut LineCountingStream) { LineCountingStream::destroy(this) }
}

unsafe extern "C" fn line_counting_stream_vtable_destroy(p0: *mut LineCountingStream) {
    LineCountingStream::destroy(p0)
}
unsafe extern "C" fn line_counting_stream_vtable_delete(p0: *mut LineCountingStream) {
    LineCountingStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn line_counting_stream_vtable_destroy_2(p0: *mut basic_streambuf) {
    LineCountingStream::destroy(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_streambuf)) as *mut LineCountingStream
    )
}
unsafe extern "C" fn line_counting_stream_vtable_delete_2(p0: *mut basic_streambuf) {
    LineCountingStream::destroy(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_streambuf)) as *mut LineCountingStream
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_streambuf)) as *mut rt::c_void);
}
unsafe extern "C" fn line_counting_stream_vtable_imbue(p0: *mut basic_streambuf, p1: *const locale) {
    basic_streambuf::imbue(p0, p1)
}
unsafe extern "C" fn line_counting_stream_vtable_setbuf(
    p0: *mut basic_streambuf,
    p1: *mut i8,
    p2: isize,
) -> *mut basic_streambuf {
    basic_streambuf::setbuf(p0, p1, p2)
}
unsafe extern "C" fn line_counting_stream_vtable_seekoff(
    p0: *mut basic_streambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> fpos {
    basic_streambuf::seekoff(p0, p1, p2, p3)
}
unsafe extern "C" fn line_counting_stream_vtable_seekpos(p0: *mut basic_streambuf, p1: fpos, p2: u32) -> fpos {
    basic_streambuf::seekpos(p0, p1, p2)
}
unsafe extern "C" fn line_counting_stream_vtable_sync(p0: *mut basic_streambuf) -> i32 { basic_streambuf::sync(p0) }
unsafe extern "C" fn line_counting_stream_vtable_showmanyc(p0: *mut basic_streambuf) -> isize {
    basic_streambuf::showmanyc(p0)
}
unsafe extern "C" fn line_counting_stream_vtable_xsgetn(p0: *mut basic_streambuf, p1: *mut i8, p2: isize) -> isize {
    basic_streambuf::xsgetn(p0, p1, p2)
}
unsafe extern "C" fn line_counting_stream_vtable_underflow(p0: *mut basic_streambuf) -> i32 {
    basic_streambuf::underflow(p0)
}
unsafe extern "C" fn line_counting_stream_vtable_uflow(p0: *mut basic_streambuf) -> i32 { basic_streambuf::uflow(p0) }
unsafe extern "C" fn line_counting_stream_vtable_pbackfail(p0: *mut basic_streambuf, p1: i32) -> i32 {
    basic_streambuf::pbackfail(p0, p1)
}
unsafe extern "C" fn line_counting_stream_vtable_xsputn(p0: *mut basic_streambuf, p1: *const i8, p2: isize) -> isize {
    basic_streambuf::xsputn(p0, p1, p2)
}
unsafe extern "C" fn line_counting_stream_vtable_overflow(p0: *mut basic_streambuf, p1: i32) -> i32 {
    LineCountingStream::overflow(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_streambuf)) as *mut LineCountingStream,
        p1,
    )
}
unsafe extern "C" fn line_counting_stream_vtable_destroy_3(p0: *mut basic_ios) {
    LineCountingStream::destroy(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)) as *mut LineCountingStream
    )
}
unsafe extern "C" fn line_counting_stream_vtable_delete_3(p0: *mut basic_ios) {
    LineCountingStream::destroy(
        (p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)) as *mut LineCountingStream
    );
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(LineCountingStream, base_basic_ios)) as *mut rt::c_void);
}
pub static LINE_COUNTING_STREAM_VTABLE: rt::Const<(
    rt::VTableOf<LineCountingStreamVtable, 1>,
    rt::VTable<BasicStreambufVtable>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(LineCountingStream, base_basic_ios) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LineCountingStreamVtable {
            destroy: line_counting_stream_vtable_destroy,
            delete: line_counting_stream_vtable_delete,
            overflow: LineCountingStream::overflow,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(LineCountingStream, base_basic_streambuf) as isize),
        type_info: std::ptr::null(),
        slots: BasicStreambufVtable {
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
        type_info: std::ptr::null(),
        slots: BasicIosVtable {
            destroy: line_counting_stream_vtable_destroy_3,
            delete: line_counting_stream_vtable_delete_3,
        },
    },
));

unsafe extern "C" fn line_counting_stream_vtt_destroy(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn line_counting_stream_vtt_delete(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn line_counting_stream_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(88) as *mut basic_ostream)
}
unsafe extern "C" fn line_counting_stream_vtt_delete_2(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(88) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(88) as *mut rt::c_void);
}
static LINE_COUNTING_STREAM_VTT_TABLES: rt::Const<(
    rt::VTableOf<BasicOstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [88],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOstreamVtable {
            destroy: line_counting_stream_vtt_destroy,
            delete: line_counting_stream_vtt_delete,
        },
    },
    rt::VTableOf {
        offsets: [-88],
        offset_to_top: -88,
        type_info: std::ptr::null(),
        slots: BasicIosVtable {
            destroy: line_counting_stream_vtt_destroy_2,
            delete: line_counting_stream_vtt_delete_2,
        },
    },
));
pub static LINE_COUNTING_STREAM_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const LINE_COUNTING_STREAM_VTABLE.0.0.slots as *const rt::Table,
    &raw const LINE_COUNTING_STREAM_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const LINE_COUNTING_STREAM_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const LINE_COUNTING_STREAM_VTABLE.0.2.slots as *const rt::Table,
]);

impl MaglevPrintingVisitor {
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, graph: *mut Graph, phase: MaglevPhase) {
        (*this).os = os;
        (*this).counting_stream = os as *mut LineCountingStream;
        let p = rt::operator_new(size_of::<MaglevPrintingVisitorOstream>()) as *mut MaglevPrintingVisitorOstream;
        MaglevPrintingVisitorOstream::construct(p, (*this).os, &raw mut (*this).targets);
        (*this).os_for_additional_info = UniquePtrOstream::with_p(p as *mut basic_ostream);
        SetBasicBlock::construct(&raw mut (*this).loop_headers);
        (*this).targets = VectorBasicBlockPtrAllocator_2::new();
        (*this).max_node_id = INVALID_NODE_ID;
        (*this).existing_provenance = MaglevGraphLabellerProvenance::new();
        (*this).phase = phase;
        (*this).is_maglev = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info(graph));
    }

    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        print_str((*this).os, c"Graph\n\n".as_ptr());
        for block in rt::values(Graph::begin(graph), Graph::end(graph)) {
            if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(
                BasicBlock::control_node(block) as *const NodeBase
            ) {
                SetBasicBlock::insert_move_move_2::<
                    __tree_node<*mut BasicBlock, *mut BasicBlock>,
                    (),
                    (),
                    AllocatorBasicBlockPtrTreeNode,
                >(
                    &raw mut (*this).loop_headers,
                    &mut UnconditionalControlNode::target(NodeBase::cast::<JumpLoop>(
                        BasicBlock::control_node(block) as *mut NodeBase
                    ) as *const UnconditionalControlNode),
                );
            }
            if (*this).max_node_id == INVALID_NODE_ID {
                if Self::has_regalloc_data(this) && NodeBase::has_id(BasicBlock::control_node(block) as *const NodeBase)
                {
                    (*this).max_node_id = NodeBase::id(BasicBlock::control_node(block) as *const NodeBase);
                }
            } else {
                (*this).max_node_id =
                    (*this).max_node_id.max(NodeBase::id(BasicBlock::control_node(block) as *const NodeBase));
            }
        }
        // Precalculate the maximum number of targets.
        let mut block_it = Graph::begin(graph);
        while block_it != Graph::end(graph) {
            let block = *block_it;
            replace(
                VectorBasicBlockPtrAllocator_2::begin(&raw mut (*this).targets),
                VectorBasicBlockPtrAllocator_2::end(&raw mut (*this).targets),
                &raw const block,
                &std::ptr::null_mut::<BasicBlock>(),
            );
            if ne_tree_const_iterator::<*mut BasicBlock, __tree_node<*mut BasicBlock, *mut BasicBlock>>(
                SetBasicBlock::find::<__tree_node<*mut BasicBlock, *mut BasicBlock>, (), ()>(
                    &raw mut (*this).loop_headers,
                    &raw const block,
                ),
                SetBasicBlock::end(&raw mut (*this).loop_headers),
            ) {
                add_target(&raw mut (*this).targets, block);
            }
            let node = BasicBlock::control_node(block);
            if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(node as *const NodeBase) {
                let target = UnconditionalControlNode::target(
                    NodeBase::cast::<JumpLoop>(node as *mut NodeBase) as *const UnconditionalControlNode
                );
                replace(
                    VectorBasicBlockPtrAllocator_2::begin(&raw mut (*this).targets),
                    VectorBasicBlockPtrAllocator_2::end(&raw mut (*this).targets),
                    &raw const target,
                    &std::ptr::null_mut::<BasicBlock>(),
                );
            } else if NodeBase::is_unconditional_control_node(node as *const NodeBase) {
                add_target_if_not_next(
                    &raw mut (*this).targets,
                    UnconditionalControlNode::target(NodeBase::cast::<UnconditionalControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<SetUsizeAllocator>(),
                );
            } else if NodeBase::is_branch_control_node(node as *const NodeBase) {
                add_target_if_not_next(
                    &raw mut (*this).targets,
                    BranchControlNode::if_true(NodeBase::cast::<BranchControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<SetUsizeAllocator>(),
                );
                add_target_if_not_next(
                    &raw mut (*this).targets,
                    BranchControlNode::if_false(NodeBase::cast::<BranchControlNode>(node as *mut NodeBase)),
                    *block_it.add(1),
                    std::ptr::null_mut::<SetUsizeAllocator>(),
                );
            } else if NodeBase::is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>(node as *const NodeBase) {
                let mut i: i32 = 0;
                while i < Switch::size(NodeBase::cast::<Switch>(node as *mut NodeBase)) {
                    let target = Switch::targets(NodeBase::cast::<Switch>(node as *mut NodeBase)).offset(i as isize)
                        as *const BasicBlockRef;
                    add_target_if_not_next(
                        &raw mut (*this).targets,
                        BasicBlockRef::block_ptr(target),
                        *block_it.add(1),
                        std::ptr::null_mut::<SetUsizeAllocator>(),
                    );
                    i += 1;
                }
                if Switch::has_fallthrough(NodeBase::cast::<Switch>(node as *mut NodeBase)) {
                    let fallthrough_target = Switch::fallthrough(NodeBase::cast::<Switch>(node as *mut NodeBase));
                    add_target_if_not_next(
                        &raw mut (*this).targets,
                        fallthrough_target,
                        *block_it.add(1),
                        std::ptr::null_mut::<SetUsizeAllocator>(),
                    );
                }
            }
            block_it = block_it.add(1);
        }
    }

    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let mut loop_position: usize = usize::MAX;
        if SetBasicBlock::erase_k::<__tree_node<*mut BasicBlock, *mut BasicBlock>, AllocatorBasicBlockPtrTreeNode>(
            &raw mut (*this).loop_headers,
            &raw const block,
        ) > 0
        {
            loop_position = add_target(&raw mut (*this).targets, block);
        }
        let mut saw_start = false;
        let mut current_color: i32 = -1;
        let mut line_color: i32 = -1;
        let mut i: usize = 0;
        while i < VectorBasicBlockPtrAllocator_2::size(&raw const (*this).targets) {
            let mut desired_color = line_color;
            let mut c = Connection::new();
            if saw_start {
                Connection::add_horizontal(&raw mut c);
            }
            // If this is one of the arrows pointing to this block, terminate the
            // line by connecting it rightwards.
            if *VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).targets, i) == block {
                // Update the color of the line.
                desired_color = (i % 6 + 1) as i32;
                line_color = desired_color;
                Connection::connect(&raw mut c, RIGHT);
                // If this is the loop header, go down instead of up and don't clear
                // the target.
                if i == loop_position {
                    Connection::connect(&raw mut c, BOTTOM);
                } else {
                    Connection::connect(&raw mut c, TOP);
                    *VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).targets, i) =
                        std::ptr::null_mut::<BasicBlock>();
                }
                saw_start = true;
            } else if c.connected == 0
                && !(*VectorBasicBlockPtrAllocator_2::index(&raw mut (*this).targets, i)).is_null()
            {
                // If this is another arrow, connect it, but only if that doesn't
                // clobber any existing drawing. Set the current color, but don't update
                // the overall color.
                desired_color = (i % 6 + 1) as i32;
                Connection::add_vertical(&raw mut c);
            }
            if (*V8_FLAGS.p()).log_colour.to_bool() && current_color != desired_color && desired_color != -1 {
                print_str(
                    basic_ostream::shl_i32(print_str((*this).os, c"\x1b[0;3".as_ptr()), desired_color),
                    c"m".as_ptr(),
                );
                current_color = desired_color;
            }
            print_connection((*this).os, c);
            i += 1;
        }
        print_str((*this).os, if saw_start { c"►".as_ptr() } else { c" ".as_ptr() });
        if (*V8_FLAGS.p()).log_colour.to_bool() {
            print_str((*this).os, c"\x1b[0m".as_ptr());
        }
        basic_ostream::shl_u32(print_str((*this).os, c"Block b".as_ptr()), BasicBlock::id(block));
        if BasicBlock::has_state(block) && MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(block))
        {
            print_str((*this).os, c" (resumable)".as_ptr());
        }
        if BasicBlock::is_exception_handler_block(block) {
            print_str((*this).os, c" (exception handler)".as_ptr());
        }
        if BasicBlock::is_loop(block) && BasicBlock::has_state(block) {
            if MergePointInterpreterFrameState::is_loop_with_peeled_iteration(BasicBlock::state(block)) {
                print_str((*this).os, c" peeled".as_ptr());
            }
            let loop_effects = LoopMergePointInterpreterFrameState::loop_effects(
                MergePointInterpreterFrameState::as_loop_header(BasicBlock::state(block)),
            );
            if !loop_effects.is_null() {
                print_str((*this).os, c" (effects:".as_ptr());
                if (*loop_effects).unstable_aspects_cleared {
                    print_str((*this).os, c" ua".as_ptr());
                }
                if (*loop_effects).elements_kind_transitioned {
                    print_str((*this).os, c" et".as_ptr());
                }
                if SetValueNodePtrTupleZoneAllocator::size(&raw const (*loop_effects).context_slot_written.base) != 0 {
                    basic_ostream::shl_usize(
                        print_str((*this).os, c" c".as_ptr()),
                        SetValueNodePtrTupleZoneAllocator::size(&raw const (*loop_effects).context_slot_written.base),
                    );
                }
                if SetValueNodePtrZoneAllocator::size(&raw const (*loop_effects).objects_written.base) != 0 {
                    basic_ostream::shl_usize(
                        print_str((*this).os, c" o".as_ptr()),
                        SetValueNodePtrZoneAllocator::size(&raw const (*loop_effects).objects_written.base),
                    );
                }
                if SetPropertyKey::size(&raw const (*loop_effects).keys_cleared.base) != 0 {
                    basic_ostream::shl_usize(
                        print_str((*this).os, c" k".as_ptr()),
                        SetPropertyKey::size(&raw const (*loop_effects).keys_cleared.base),
                    );
                }
                print_str((*this).os, c")".as_ptr());
            }
        }
        print_str((*this).os, c"\n".as_ptr());
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info),
            1,
        );
        BlockProcessResult::Continue
    }
}

pub unsafe fn print_input_location_and_advance(
    os: *mut basic_ostream,
    node: *mut ValueNode,
    input_location: *mut *mut InputLocation,
) {
    let allocation = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
        &raw mut (*node).base.base,
    );
    if !allocation.is_null() {
        if InlinedAllocation::has_been_analysed(allocation) && InlinedAllocation::has_been_elided(allocation) {
            print_str(os, c"(elided)".as_ptr());
            return;
        }
    }
    if !(*input_location).is_null() {
        print_instruction_operand(os, ValueLocation::operand_mut(*input_location as *mut ValueLocation));
        *input_location = (*input_location).add(1);
    }
}

pub unsafe fn print_single_deopt_frame(
    os: *mut basic_ostream,
    frame: *const DeoptFrame,
    current_input_location: *mut *mut InputLocation,
    mut lazy_deopt_info_if_top_frame: *mut LazyDeoptInfo,
) {
    match DeoptFrame::type_(frame) {
        FrameType::InterpretedFrame => {
            print_bytecode_offset(
                print_str(os, c"@".as_ptr()),
                InterpretedDeoptFrame::bytecode_position(DeoptFrame::as_interpreted(frame)),
            );
            if !(*V8_FLAGS.p()).print_maglev_deopt_verbose.to_bool() {
                let mut count: i32 = 0;
                CompactInterpreterFrameState::for_each_value_const::<PrintSingleDeoptFrameClosure>(
                    InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                    InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                    &mut PrintSingleDeoptFrameClosure { count: &raw mut count },
                );
                print_str(basic_ostream::shl_i32(print_str(os, c" (".as_ptr()), count), c" live vars)".as_ptr());
                return;
            }
            print_str(os, c" : {".as_ptr());
            print_str(
                print_print_node_label(
                    print_str(os, c"<closure>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted(frame))).base.base,
                    ),
                ),
                c":".as_ptr(),
            );
            print_input_location_and_advance(
                os,
                InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted(frame)),
                current_input_location,
            );
            CompactInterpreterFrameState::for_each_value_const::<PrintSingleDeoptFrameClosure_2>(
                InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame)),
                InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame)),
                &mut PrintSingleDeoptFrameClosure_2 {
                    os,
                    lazy_deopt_info_if_top_frame: &raw mut lazy_deopt_info_if_top_frame,
                    current_input_location,
                },
            );
            print_str(os, c"}".as_ptr());
        }
        FrameType::ConstructInvokeStubFrame => {
            print_str(os, c"@ConstructInvokeStub".as_ptr());
            if !(*V8_FLAGS.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            print_str(os, c" : {".as_ptr());
            print_str(
                print_print_node_label(
                    print_str(os, c"<this>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub(
                            frame,
                        )))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            print_input_location_and_advance(
                os,
                ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub(frame)),
                current_input_location,
            );
            print_str(
                print_print_node_label(
                    print_str(os, c", <context>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub(
                            frame,
                        )))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            print_input_location_and_advance(
                os,
                ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub(frame)),
                current_input_location,
            );
            print_str(os, c"}".as_ptr());
        }
        FrameType::InlinedArgumentsFrame => {
            print_bytecode_offset(
                print_str(os, c"@".as_ptr()),
                InlinedArgumentsDeoptFrame::bytecode_position(DeoptFrame::as_inlined_arguments(frame)),
            );
            if !(*V8_FLAGS.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            print_str(os, c" : {".as_ptr());
            let arguments = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
            print_str(
                print_print_node_label(
                    print_str(os, c"<this>:".as_ptr()),
                    &PrintNodeLabel::new(&raw const (**arguments.index(0)).base.base),
                ),
                c":".as_ptr(),
            );
            print_input_location_and_advance(os, *arguments.index(0), current_input_location);
            if arguments.size() > 1 {
                print_str(os, c", ".as_ptr());
            }
            for i in 1..arguments.size() {
                print_str(
                    print_print_node_label(
                        print_str(basic_ostream::shl_usize(print_str(os, c"a".as_ptr()), i - 1), c":".as_ptr()),
                        &PrintNodeLabel::new(&raw const (**arguments.index(i)).base.base),
                    ),
                    c":".as_ptr(),
                );
                print_input_location_and_advance(os, *arguments.index(i), current_input_location);
                print_str(os, c", ".as_ptr());
            }
            print_str(os, c"}".as_ptr());
        }
        FrameType::BuiltinContinuationFrame => {
            print_str(
                print_str(os, c"@".as_ptr()),
                Builtins::name(*BuiltinContinuationDeoptFrame::builtin_id(DeoptFrame::as_builtin_continuation(frame))),
            );
            if !(*V8_FLAGS.p()).print_maglev_deopt_verbose.to_bool() {
                return;
            }
            print_str(os, c" : {".as_ptr());
            let mut arg_index: i32 = 0;
            let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
            for node in rt::values(range.begin(), range.end()) {
                print_str(
                    print_print_node_label(
                        print_str(basic_ostream::shl_i32(print_str(os, c"a".as_ptr()), arg_index), c":".as_ptr()),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ),
                    c":".as_ptr(),
                );
                print_input_location_and_advance(os, node, current_input_location);
                arg_index = arg_index.wrapping_add(1);
                print_str(os, c", ".as_ptr());
            }
            print_str(
                print_print_node_label(
                    print_str(os, c"<context>:".as_ptr()),
                    &PrintNodeLabel::new(
                        &raw const (*BuiltinContinuationDeoptFrame::context_const(
                            DeoptFrame::as_builtin_continuation(frame),
                        ))
                        .base
                        .base,
                    ),
                ),
                c":".as_ptr(),
            );
            print_input_location_and_advance(
                os,
                BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation(frame)),
                current_input_location,
            );
            print_str(os, c"}".as_ptr());
        }
    }
    if (*V8_FLAGS.p()).print_maglev_deopt_verbose.to_bool() {
        print_str(
            basic_ostream::shl_void(print_str(os, c" (addr:".as_ptr()), frame as *const rt::c_void),
            c")".as_ptr(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSingleDeoptFrameClosure {
    pub count: *mut i32,
}

impl PrintSingleDeoptFrameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintSingleDeoptFrameClosure_2 {
    pub os: *mut basic_ostream,
    pub lazy_deopt_info_if_top_frame: *mut *mut LazyDeoptInfo,
    pub current_input_location: *mut *mut InputLocation,
}

impl PrintSingleDeoptFrameClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str((*this).os, c", ".as_ptr()), {
                    Register::to_string(t.p(), &raw const reg);
                    t.live()
                }),
                c":".as_ptr(),
            );
        }
        if !(*(*this).lazy_deopt_info_if_top_frame).is_null()
            && LazyDeoptInfo::is_result_register(*(*this).lazy_deopt_info_if_top_frame, reg)
        {
            print_str((*this).os, c"<result>".as_ptr());
            if !(*(*this).current_input_location).is_null() {
                *(*this).current_input_location = (*(*this).current_input_location).add(1);
            }
        } else {
            print_str(
                print_print_node_label((*this).os, &PrintNodeLabel::new(&raw const (*node).base.base)),
                c":".as_ptr(),
            );
            print_input_location_and_advance((*this).os, node, (*this).current_input_location);
        }
    }
}

impl Call<ValueNode> for PrintSingleDeoptFrameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        PrintSingleDeoptFrameClosure::call(this, node, reg)
    }
}

impl Call<ValueNode> for PrintSingleDeoptFrameClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        PrintSingleDeoptFrameClosure_2::call(this, node, reg)
    }
}

pub unsafe fn print_virtual_object(os: *mut basic_ostream, vobj: *mut VirtualObject) {
    print_str(os, c"[".as_ptr());
    let mut is_first = true;
    VirtualObject::for_each_slot_move::<PrintVirtualObjectClosure>(
        vobj,
        &mut PrintVirtualObjectClosure { is_first: &raw mut is_first, os },
        ForEachSlotIterationMode::Default,
    );
    print_str(os, c"]".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintVirtualObjectClosure {
    pub is_first: *mut bool,
    pub os: *mut basic_ostream,
}

impl PrintVirtualObjectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value_node: *mut ValueNode, desc: Field) -> bool {
        match desc.type_ {
            FieldType::Tagged | FieldType::TrustedPointer | FieldType::Int32 | FieldType::Float64 => {
                if !*(*this).is_first {
                    print_str((*this).os, c",".as_ptr());
                }
                *(*this).is_first = false;
                print_print_node_label((*this).os, &PrintNodeLabel::new(&raw const (*value_node).base.base));
                let nested = NodeBase::try_cast::<VirtualObject, { NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(
                    &raw mut (*value_node).base.base,
                );
                if !nested.is_null() {
                    print_str((*this).os, c"=VO".as_ptr());
                    print_virtual_object((*this).os, nested);
                }
            }
            FieldType::None => {
                unreachable!();
            }
        }
        true
    }
}

impl Call_2 for PrintVirtualObjectClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value_node: *mut ValueNode, desc: Field) -> bool {
        PrintVirtualObjectClosure::call(this, value_node, desc)
    }
}

pub unsafe fn print_virtual_objects(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    frame: *const DeoptFrame,
    max_node_id: i32,
) {
    if !(*V8_FLAGS.p()).trace_deopt_verbose.to_bool() {
        return;
    }
    {
        rt::temp!(t, SetUsizeAllocator);
        rt::temp!(t_2, SetBasicBlock);
        SetUsizeAllocator::construct(t.p());
        print_vertical_arrows(
            os,
            targets,
            t.live(),
            {
                SetBasicBlock::construct(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  │       VOs : { ".as_ptr());
    let virtual_objects = DeoptFrame::get_virtual_objects(frame);
    let mut begin = virtual_objects.begin();
    let end = virtual_objects.end();
    while begin.ne(end) {
        let vo = *VirtualObjectListIterator::deref(&raw mut begin);
        print_str(print_print_node_label(os, &PrintNodeLabel::new(vo as *const NodeBase)), c"=".as_ptr());
        print_virtual_object(os, vo);
        print_str(os, c";".as_ptr());
        VirtualObjectListIterator::inc(&raw mut begin);
    }
    print_str(os, c"}\n".as_ptr());
}

pub unsafe fn print_deopt_info_input_location(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    deopt_info: *mut DeoptInfo,
    max_node_id: i32,
) {
}

pub unsafe fn recursive_print_eager_deopt(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    frame: *const DeoptFrame,
    max_node_id: i32,
    current_input_location: *mut *mut InputLocation,
) {
    if !DeoptFrame::parent_const(frame).is_null() {
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            recursive_print_eager_deopt(
                os,
                t.live(),
                DeoptFrame::parent_const(frame),
                max_node_id,
                current_input_location,
            );
        }
    }
    {
        rt::temp!(t, SetUsizeAllocator);
        rt::temp!(t_2, SetBasicBlock);
        SetUsizeAllocator::construct(t.p());
        print_vertical_arrows(
            os,
            targets,
            t.live(),
            {
                SetBasicBlock::construct(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    print_padding_u32(os, max_node_id as u32, 0);
    if DeoptFrame::parent_const(frame).is_null() {
        print_str(os, c"  ↱ eager ".as_ptr());
    } else {
        print_str(os, c"  │       ".as_ptr());
    }
    print_single_deopt_frame(os, frame, current_input_location, std::ptr::null_mut::<LazyDeoptInfo>());
    print_str(os, c"\n".as_ptr());
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        print_virtual_objects(os, t.live(), frame, max_node_id);
    }
}

pub unsafe fn print_eager_deopt(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    let deopt_info = NodeBase::eager_deopt_info(node);
    let mut current_input_location: *mut InputLocation = std::ptr::null_mut::<InputLocation>();
    if DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
        current_input_location = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
    }
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        print_deopt_info_input_location(os, t.live(), deopt_info as *mut DeoptInfo, max_node_id);
    }
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        recursive_print_eager_deopt(
            os,
            t.live(),
            DeoptInfo::top_frame(deopt_info as *mut DeoptInfo),
            max_node_id,
            &raw mut current_input_location,
        );
    }
}

pub unsafe fn maybe_print_eager_deopt(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    if NodeBase::properties(node).has_eager_deopt_info() {
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_eager_deopt(os, t.live(), node, max_node_id);
        }
    }
}

pub unsafe fn recursive_print_lazy_deopt(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    frame: *const DeoptFrame,
    max_node_id: i32,
    current_input_location: *mut *mut InputLocation,
) {
    if !DeoptFrame::parent_const(frame).is_null() {
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            recursive_print_lazy_deopt(
                os,
                t.live(),
                DeoptFrame::parent_const(frame),
                max_node_id,
                current_input_location,
            );
        }
    }
    {
        rt::temp!(t, SetUsizeAllocator);
        rt::temp!(t_2, SetBasicBlock);
        SetUsizeAllocator::construct(t.p());
        print_vertical_arrows(
            os,
            targets,
            t.live(),
            {
                SetBasicBlock::construct(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  │      ".as_ptr());
    print_single_deopt_frame(os, frame, current_input_location, std::ptr::null_mut::<LazyDeoptInfo>());
    print_str(os, c"\n".as_ptr());
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        print_virtual_objects(os, t.live(), frame, max_node_id);
    }
}

pub unsafe fn print_lazy_deopt<NodeT: Copy>(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    node: *mut NodeT,
    max_node_id: i32,
) {
    let deopt_info = NodeBase::lazy_deopt_info(node as *mut NodeBase);
    let mut current_input_location: *mut InputLocation = std::ptr::null_mut::<InputLocation>();
    if DeoptInfo::has_input_locations(deopt_info as *const DeoptInfo) {
        current_input_location = DeoptInfo::input_locations(deopt_info as *const DeoptInfo);
    }
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        print_deopt_info_input_location(os, t.live(), deopt_info as *mut DeoptInfo, max_node_id);
    }
    let top_frame = DeoptInfo::top_frame(deopt_info as *mut DeoptInfo) as *const DeoptFrame;
    if !DeoptFrame::parent_const(top_frame).is_null() {
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            recursive_print_lazy_deopt(
                os,
                t.live(),
                DeoptFrame::parent_const(top_frame),
                max_node_id,
                &raw mut current_input_location,
            );
        }
    }
    {
        rt::temp!(t, SetUsizeAllocator);
        rt::temp!(t_2, SetBasicBlock);
        SetUsizeAllocator::construct(t.p());
        print_vertical_arrows(
            os,
            targets,
            t.live(),
            {
                SetBasicBlock::construct(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(os, c"  ↳ lazy ".as_ptr());
    print_single_deopt_frame(os, top_frame, &raw mut current_input_location, deopt_info);
    print_str(os, c"\n".as_ptr());
    {
        rt::temp!(t, VectorBasicBlockPtrAllocator_2);
        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
        print_virtual_objects(os, t.live(), top_frame, max_node_id);
    }
}

pub unsafe fn print_exception_handler_point<NodeT: Copy>(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    node: *mut NodeT,
    max_node_id: i32,
) {
    // If no handler info, then we cannot throw.
    let info = NodeBase::exception_handler_info(node as *mut NodeBase);
    if !ExceptionHandlerInfo::has_exception_handler(info) || ExceptionHandlerInfo::should_lazy_deopt(info) {
        return;
    }
    let block = ExceptionHandlerInfo::catch_block(info);
    if !BasicBlock::has_phi(block) {
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            SetUsizeAllocator::construct(t.p());
            print_vertical_arrows(
                os,
                targets,
                t.live(),
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        print_padding_u32(os, max_node_id as u32, 0);
        print_str(
            basic_ostream::shl_u32(print_str(os, c"  ↳ throw (b".as_ptr()), BasicBlock::id(block)),
            c")\n".as_ptr(),
        );
        return;
    }
    let first_phi = <ThreadedListBase<Phi>>::first(BasicBlock::phis(block));
    check_not_null!(first_phi, c"(first_phi) != nullptr");
    let handler_offset = MergePointInterpreterFrameState::merge_offset(Phi::merge_state_mut(first_phi));
    // The exception handler liveness should be a subset of lazy_deopt_info one.
    let mut liveness =
        CompactInterpreterFrameState::liveness(MergePointInterpreterFrameState::frame_state(BasicBlock::state(block)));
    let lazy_frame =
        LazyDeoptInfo::get_frame_for_exception_handler(NodeBase::lazy_deopt_info(node as *mut NodeBase), info);
    {
        rt::temp!(t, SetUsizeAllocator);
        rt::temp!(t_2, SetBasicBlock);
        SetUsizeAllocator::construct(t.p());
        print_vertical_arrows(
            os,
            targets,
            t.live(),
            {
                SetBasicBlock::construct(t_2.p());
                t_2.live()
            },
            false,
        );
    }
    print_padding_u32(os, max_node_id as u32, 0);
    print_str(
        basic_ostream::shl_u32(
            print_str(basic_ostream::shl_i32(print_str(os, c"  ↳ throw @".as_ptr()), handler_offset), c" (b".as_ptr()),
            BasicBlock::id(block),
        ),
        c") : {".as_ptr(),
    );
    let mut first = true;
    CompactInterpreterFrameState::for_each_value_const::<PrintExceptionHandlerPointClosure<NodeT>>(
        InterpretedDeoptFrame::frame_state(lazy_frame),
        InterpretedDeoptFrame::unit(lazy_frame),
        &mut PrintExceptionHandlerPointClosure::<NodeT> {
            liveness: &raw mut liveness,
            first: &raw mut first,
            os,
            _of: std::marker::PhantomData,
        },
    );
    print_str(os, c"}\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExceptionHandlerPointClosure<NodeT> {
    pub liveness: *mut *const BytecodeLivenessState,
    pub first: *mut bool,
    pub os: *mut basic_ostream,
    pub _of: std::marker::PhantomData<NodeT>,
}

impl<NodeT: Copy> PrintExceptionHandlerPointClosure<NodeT> {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        if !reg.is_parameter() && !BytecodeLivenessState::register_is_live(*(*this).liveness, reg.index()) {
            // Skip, since not live at the handler offset.
            return;
        }
        if *(*this).first {
            *(*this).first = false;
        } else {
            print_str((*this).os, c", ".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_print_node_label(
                print_str(
                    print_string((*this).os, {
                        Register::to_string(t.p(), &raw const reg);
                        t.live()
                    }),
                    c":".as_ptr(),
                ),
                &PrintNodeLabel::new(&raw const (*node).base.base),
            );
        }
    }
}

impl<NodeT: Copy> Call<ValueNode> for PrintExceptionHandlerPointClosure<NodeT> {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        PrintExceptionHandlerPointClosure::<NodeT>::call(this, node, reg)
    }
}

pub unsafe fn maybe_print_lazy_deopt_or_exception_handler(
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    node: *mut NodeBase,
    max_node_id: i32,
) {
    match NodeBase::opcode(node) {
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
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<FunctionEntryStackCheck>(
                os,
                t.live(),
                NodeBase::cast::<FunctionEntryStackCheck>(node),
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
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<StoreContextSlotWithWriteBarrier>(
                os,
                t.live(),
                NodeBase::cast::<StoreContextSlotWithWriteBarrier>(node),
                max_node_id,
            );
        }
        Opcode::StoreTrustedPointerFieldWithWriteBarrier => {}
        Opcode::HandleNoHeapWritesInterrupt => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<HandleNoHeapWritesInterrupt>(
                os,
                t.live(),
                NodeBase::cast::<HandleNoHeapWritesInterrupt>(node),
                max_node_id,
            );
        }
        Opcode::ReduceInterruptBudgetForLoop => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<ReduceInterruptBudgetForLoop>(
                os,
                t.live(),
                NodeBase::cast::<ReduceInterruptBudgetForLoop>(node),
                max_node_id,
            );
        }
        Opcode::ReduceInterruptBudgetForReturn => {}
        Opcode::ThrowReferenceErrorIfTdzHole => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ThrowReferenceErrorIfTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowReferenceErrorIfTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ThrowReferenceErrorIfTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowReferenceErrorIfTdzHole>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ThrowSuperNotCalledIfTdzHole => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ThrowSuperNotCalledIfTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowSuperNotCalledIfTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ThrowSuperNotCalledIfTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowSuperNotCalledIfTdzHole>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ThrowSuperAlreadyCalledIfNotTdzHole => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ThrowSuperAlreadyCalledIfNotTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ThrowSuperAlreadyCalledIfNotTdzHole>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowSuperAlreadyCalledIfNotTdzHole>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ThrowIfNotCallable => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ThrowIfNotCallable>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowIfNotCallable>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ThrowIfNotCallable>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowIfNotCallable>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ThrowIfNotSuperConstructor => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ThrowIfNotSuperConstructor>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowIfNotSuperConstructor>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ThrowIfNotSuperConstructor>(
                    os,
                    t.live(),
                    NodeBase::cast::<ThrowIfNotSuperConstructor>(node),
                    max_node_id,
                );
            }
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
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<maglev_ir::Call>(os, t.live(), NodeBase::cast::<maglev_ir::Call>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<maglev_ir::Call>(
                    os,
                    t.live(),
                    NodeBase::cast::<maglev_ir::Call>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallBuiltin => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallBuiltin>(os, t.live(), NodeBase::cast::<CallBuiltin>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallBuiltin>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallBuiltin>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallForwardVarargs => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallForwardVarargs>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallForwardVarargs>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallForwardVarargs>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallForwardVarargs>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallRuntime => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallRuntime>(os, t.live(), NodeBase::cast::<CallRuntime>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallRuntime>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallRuntime>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallWithArrayLike => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallWithArrayLike>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallWithArrayLike>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallWithArrayLike>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallWithArrayLike>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallWithSpread => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallWithSpread>(os, t.live(), NodeBase::cast::<CallWithSpread>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallWithSpread>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallWithSpread>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallKnownApiFunction => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallKnownApiFunction>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownApiFunction>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallKnownApiFunction>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownApiFunction>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallKnownBuiltin => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallKnownBuiltin>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownBuiltin>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallKnownBuiltin>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownBuiltin>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallKnownJSFunction => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallKnownJSFunction>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownJSFunction>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallKnownJSFunction>(
                    os,
                    t.live(),
                    NodeBase::cast::<CallKnownJSFunction>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CallSelf => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CallSelf>(os, t.live(), NodeBase::cast::<CallSelf>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CallSelf>(os, t.live(), NodeBase::cast::<CallSelf>(node), max_node_id);
            }
        }
        Opcode::Construct => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<Construct>(os, t.live(), NodeBase::cast::<Construct>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<Construct>(
                    os,
                    t.live(),
                    NodeBase::cast::<Construct>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ConstructForwardVarargs => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ConstructForwardVarargs>(
                    os,
                    t.live(),
                    NodeBase::cast::<ConstructForwardVarargs>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ConstructForwardVarargs>(
                    os,
                    t.live(),
                    NodeBase::cast::<ConstructForwardVarargs>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CheckConstructResult => {}
        Opcode::CheckDerivedConstructResult => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CheckDerivedConstructResult>(
                    os,
                    t.live(),
                    NodeBase::cast::<CheckDerivedConstructResult>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CheckDerivedConstructResult>(
                    os,
                    t.live(),
                    NodeBase::cast::<CheckDerivedConstructResult>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ConstructWithSpread => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ConstructWithSpread>(
                    os,
                    t.live(),
                    NodeBase::cast::<ConstructWithSpread>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ConstructWithSpread>(
                    os,
                    t.live(),
                    NodeBase::cast::<ConstructWithSpread>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ConvertReceiver => {}
        Opcode::ConvertHoleToUndefined => {}
        Opcode::CreateArrayLiteral => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CreateArrayLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateArrayLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CreateArrayLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateArrayLiteral>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CreateShallowArrayLiteral => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CreateShallowArrayLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateShallowArrayLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CreateShallowArrayLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateShallowArrayLiteral>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CreateObjectLiteral => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CreateObjectLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateObjectLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CreateObjectLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateObjectLiteral>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CreateShallowObjectLiteral => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CreateShallowObjectLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateShallowObjectLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CreateShallowObjectLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateShallowObjectLiteral>(node),
                    max_node_id,
                );
            }
        }
        Opcode::CreateFunctionContext => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<CreateFunctionContext>(
                os,
                t.live(),
                NodeBase::cast::<CreateFunctionContext>(node),
                max_node_id,
            );
        }
        Opcode::CreateClosure => {}
        Opcode::FastCreateClosure => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<FastCreateClosure>(os, t.live(), NodeBase::cast::<FastCreateClosure>(node), max_node_id);
        }
        Opcode::CreateRegExpLiteral => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<CreateRegExpLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateRegExpLiteral>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<CreateRegExpLiteral>(
                    os,
                    t.live(),
                    NodeBase::cast::<CreateRegExpLiteral>(node),
                    max_node_id,
                );
            }
        }
        Opcode::DeleteProperty => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<DeleteProperty>(os, t.live(), NodeBase::cast::<DeleteProperty>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<DeleteProperty>(
                    os,
                    t.live(),
                    NodeBase::cast::<DeleteProperty>(node),
                    max_node_id,
                );
            }
        }
        Opcode::EnsureWritableFastElements => {}
        Opcode::ExtendPropertiesBackingStore => {}
        Opcode::InlinedAllocation => {}
        Opcode::ForInPrepare => {}
        Opcode::ForInNext => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ForInNext>(os, t.live(), NodeBase::cast::<ForInNext>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ForInNext>(
                    os,
                    t.live(),
                    NodeBase::cast::<ForInNext>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GeneratorRestoreRegister => {}
        Opcode::GetIterator => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GetIterator>(os, t.live(), NodeBase::cast::<GetIterator>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GetIterator>(
                    os,
                    t.live(),
                    NodeBase::cast::<GetIterator>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GetSecondReturnedValue => {}
        Opcode::GetTemplateObject => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GetTemplateObject>(
                    os,
                    t.live(),
                    NodeBase::cast::<GetTemplateObject>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GetTemplateObject>(
                    os,
                    t.live(),
                    NodeBase::cast::<GetTemplateObject>(node),
                    max_node_id,
                );
            }
        }
        Opcode::HasInPrototypeChain => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<HasInPrototypeChain>(
                    os,
                    t.live(),
                    NodeBase::cast::<HasInPrototypeChain>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<HasInPrototypeChain>(
                    os,
                    t.live(),
                    NodeBase::cast::<HasInPrototypeChain>(node),
                    max_node_id,
                );
            }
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
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<LoadGlobal>(os, t.live(), NodeBase::cast::<LoadGlobal>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<LoadGlobal>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadGlobal>(node),
                    max_node_id,
                );
            }
        }
        Opcode::LoadNamedGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<LoadNamedGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadNamedGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<LoadNamedGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadNamedGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::LoadNamedFromSuperGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<LoadNamedFromSuperGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadNamedFromSuperGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<LoadNamedFromSuperGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadNamedFromSuperGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::LoadDictionaryField => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<LoadDictionaryField>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadDictionaryField>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<LoadDictionaryField>(
                    os,
                    t.live(),
                    NodeBase::cast::<LoadDictionaryField>(node),
                    max_node_id,
                );
            }
        }
        Opcode::MaybeGrowFastElements => {}
        Opcode::MigrateMapIfNeeded => {}
        Opcode::SetNamedGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<SetNamedGeneric>(os, t.live(), NodeBase::cast::<SetNamedGeneric>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<SetNamedGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<SetNamedGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::DefineNamedOwnGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<DefineNamedOwnGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<DefineNamedOwnGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<DefineNamedOwnGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<DefineNamedOwnGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::StoreInArrayLiteralGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<StoreInArrayLiteralGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<StoreInArrayLiteralGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<StoreInArrayLiteralGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<StoreInArrayLiteralGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::StoreGlobal => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<StoreGlobal>(os, t.live(), NodeBase::cast::<StoreGlobal>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<StoreGlobal>(
                    os,
                    t.live(),
                    NodeBase::cast::<StoreGlobal>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GetKeyedGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GetKeyedGeneric>(os, t.live(), NodeBase::cast::<GetKeyedGeneric>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GetKeyedGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<GetKeyedGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::SetKeyedGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<SetKeyedGeneric>(os, t.live(), NodeBase::cast::<SetKeyedGeneric>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<SetKeyedGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<SetKeyedGeneric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::DefineKeyedOwnGeneric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<DefineKeyedOwnGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<DefineKeyedOwnGeneric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<DefineKeyedOwnGeneric>(
                    os,
                    t.live(),
                    NodeBase::cast::<DefineKeyedOwnGeneric>(node),
                    max_node_id,
                );
            }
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
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<StringEqual>(os, t.live(), NodeBase::cast::<StringEqual>(node), max_node_id);
        }
        Opcode::StringLength => {}
        Opcode::StringConcat => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<StringConcat>(os, t.live(), NodeBase::cast::<StringConcat>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<StringConcat>(
                    os,
                    t.live(),
                    NodeBase::cast::<StringConcat>(node),
                    max_node_id,
                );
            }
        }
        Opcode::StringIndexOf => {}
        Opcode::StringLocaleCompareIntl => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<StringLocaleCompareIntl>(
                    os,
                    t.live(),
                    NodeBase::cast::<StringLocaleCompareIntl>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<StringLocaleCompareIntl>(
                    os,
                    t.live(),
                    NodeBase::cast::<StringLocaleCompareIntl>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ConsStringMap => {}
        Opcode::UnwrapStringWrapper => {}
        Opcode::ToBoolean => {}
        Opcode::ToBooleanLogicalNot => {}
        Opcode::AllocateElementsArray => {}
        Opcode::TaggedEqual => {}
        Opcode::TaggedNotEqual => {}
        Opcode::TestInstanceOf => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<TestInstanceOf>(os, t.live(), NodeBase::cast::<TestInstanceOf>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<TestInstanceOf>(
                    os,
                    t.live(),
                    NodeBase::cast::<TestInstanceOf>(node),
                    max_node_id,
                );
            }
        }
        Opcode::TestUndetectable => {}
        Opcode::TestTypeOf => {}
        Opcode::ToName => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ToName>(os, t.live(), NodeBase::cast::<ToName>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ToName>(os, t.live(), NodeBase::cast::<ToName>(node), max_node_id);
            }
        }
        Opcode::ToNumberOrNumeric => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ToNumberOrNumeric>(
                    os,
                    t.live(),
                    NodeBase::cast::<ToNumberOrNumeric>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ToNumberOrNumeric>(
                    os,
                    t.live(),
                    NodeBase::cast::<ToNumberOrNumeric>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ToObject => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ToObject>(os, t.live(), NodeBase::cast::<ToObject>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ToObject>(os, t.live(), NodeBase::cast::<ToObject>(node), max_node_id);
            }
        }
        Opcode::ToString => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ToString>(os, t.live(), NodeBase::cast::<ToString>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ToString>(os, t.live(), NodeBase::cast::<ToString>(node), max_node_id);
            }
        }
        Opcode::TransitionElementsKind => {}
        Opcode::Int32ToString => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<Int32ToString>(os, t.live(), NodeBase::cast::<Int32ToString>(node), max_node_id);
        }
        Opcode::Float64ToString => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<Float64ToString>(os, t.live(), NodeBase::cast::<Float64ToString>(node), max_node_id);
        }
        Opcode::SmiToString => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<SmiToString>(os, t.live(), NodeBase::cast::<SmiToString>(node), max_node_id);
        }
        Opcode::NumberToString => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<NumberToString>(os, t.live(), NodeBase::cast::<NumberToString>(node), max_node_id);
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
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericAdd>(os, t.live(), NodeBase::cast::<GenericAdd>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericAdd>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericAdd>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericSubtract => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericSubtract>(os, t.live(), NodeBase::cast::<GenericSubtract>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericSubtract>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericSubtract>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericMultiply => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericMultiply>(os, t.live(), NodeBase::cast::<GenericMultiply>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericMultiply>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericMultiply>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericDivide => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericDivide>(os, t.live(), NodeBase::cast::<GenericDivide>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericDivide>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericDivide>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericModulus => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericModulus>(os, t.live(), NodeBase::cast::<GenericModulus>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericModulus>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericModulus>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericExponentiate => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericExponentiate>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericExponentiate>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericExponentiate>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericExponentiate>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericBitwiseAnd => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericBitwiseAnd>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseAnd>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericBitwiseAnd>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseAnd>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericBitwiseOr => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericBitwiseOr>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseOr>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericBitwiseOr>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseOr>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericBitwiseXor => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericBitwiseXor>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseXor>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericBitwiseXor>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseXor>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericShiftLeft => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericShiftLeft>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftLeft>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericShiftLeft>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftLeft>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericShiftRight => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericShiftRight>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftRight>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericShiftRight>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftRight>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericShiftRightLogical => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericShiftRightLogical>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftRightLogical>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericShiftRightLogical>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericShiftRightLogical>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericBitwiseNot => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericBitwiseNot>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseNot>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericBitwiseNot>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericBitwiseNot>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericNegate => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericNegate>(os, t.live(), NodeBase::cast::<GenericNegate>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericNegate>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericNegate>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericIncrement => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericIncrement>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericIncrement>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericIncrement>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericIncrement>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericDecrement => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericDecrement>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericDecrement>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericDecrement>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericDecrement>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericEqual => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericEqual>(os, t.live(), NodeBase::cast::<GenericEqual>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericEqual>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericStrictEqual => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericStrictEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericStrictEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericStrictEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericStrictEqual>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericLessThan => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericLessThan>(os, t.live(), NodeBase::cast::<GenericLessThan>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericLessThan>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericLessThan>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericLessThanOrEqual => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericLessThanOrEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericLessThanOrEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericLessThanOrEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericLessThanOrEqual>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericGreaterThan => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericGreaterThan>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericGreaterThan>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericGreaterThan>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericGreaterThan>(node),
                    max_node_id,
                );
            }
        }
        Opcode::GenericGreaterThanOrEqual => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<GenericGreaterThanOrEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericGreaterThanOrEqual>(node),
                    max_node_id,
                );
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<GenericGreaterThanOrEqual>(
                    os,
                    t.live(),
                    NodeBase::cast::<GenericGreaterThanOrEqual>(node),
                    max_node_id,
                );
            }
        }
        Opcode::BigIntBinaryOperation => {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
            print_lazy_deopt::<BigIntBinaryOperation>(
                os,
                t.live(),
                NodeBase::cast::<BigIntBinaryOperation>(node),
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
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<ObjectIsArray>(os, t.live(), NodeBase::cast::<ObjectIsArray>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<ObjectIsArray>(
                    os,
                    t.live(),
                    NodeBase::cast::<ObjectIsArray>(node),
                    max_node_id,
                );
            }
        }
        Opcode::ProcessWasmArgument => {}
        Opcode::Abort => {}
        Opcode::Return => {}
        Opcode::Deopt => {}
        Opcode::Throw => {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_lazy_deopt::<Throw>(os, t.live(), NodeBase::cast::<Throw>(node), max_node_id);
            }
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), targets);
                print_exception_handler_point::<Throw>(os, t.live(), NodeBase::cast::<Throw>(node), max_node_id);
            }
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
    os: *mut basic_ostream,
    targets: *mut VectorBasicBlockPtrAllocator_2,
    provenance: MaglevGraphLabellerProvenance,
    existing_provenance: MaglevGraphLabellerProvenance,
) {
    if !(*V8_FLAGS.p()).maglev_print_provenance.to_bool() {
        return;
    }
    let mut no_gc = PerThreadAssertScopeEmpty::<false>::new();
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
        script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
            SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                .arrow()
                .arrow(),
        ));
        // TODO(olivf): Make this background thread safe. Script::get_position_info
        // accesses string content without a guard, which is unsafe on background
        // threads.
        let mut skip_position_info = false;
        if !provenance.unit.is_null() {
            let broker = MaglevCompilationUnit::broker(provenance.unit);
            if !broker.is_null() {
                let local_isolate = JSHeapBroker::local_isolate(broker);
                if !local_isolate.is_null() && !LocalIsolate::is_main_thread(local_isolate) {
                    skip_position_info = true;
                }
            }
        }
        if !skip_position_info {
            has_position_info = Script::get_position_info(
                script.arrow(),
                provenance.position.script_offset(),
                &raw mut position_info,
                OffsetFlag::WithOffset,
            );
        }
        needs_function_print = true;
    }
    // Do the actual function + position print.
    if needs_function_print {
        if script.base.is_null() {
            script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                    .arrow()
                    .arrow(),
            ));
        }
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            SetUsizeAllocator::construct(t.p());
            print_vertical_arrows(
                os,
                targets,
                t.live(),
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        if (*V8_FLAGS.p()).log_colour.to_bool() {
            print_str(os, c"\x1b[1;34m".as_ptr());
        }
        print_object(
            print_str(
                print_object(
                    os,
                    TaggedObject::from_tagged_impl(
                        SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(provenance.unit))
                            .deref()
                            .base
                            .base,
                    ),
                ),
                c" (".as_ptr(),
            ),
            Script::get_name_or_source_url(script.arrow()),
        );
        if has_position_info {
            basic_ostream::shl_i32(
                print_str(basic_ostream::shl_i32(print_str(os, c":".as_ptr()), position_info.line), c":".as_ptr()),
                position_info.column,
            );
        } else if provenance.position.is_known() {
            basic_ostream::shl_i32(print_str(os, c"@".as_ptr()), provenance.position.script_offset());
        }
        print_str(os, c")\n".as_ptr());
        if (*V8_FLAGS.p()).log_colour.to_bool() {
            print_str(os, c"\x1b[m".as_ptr());
        }
    }
    // Print current bytecode every time the offset or current compilation unit
    // (i.e. bytecode array) changes.
    if !provenance.bytecode_offset.is_none()
        && (provenance.bytecode_offset.ne(existing_provenance.bytecode_offset)
            || provenance.unit != existing_provenance.unit)
    {
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            SetUsizeAllocator::construct(t.p());
            print_vertical_arrows(
                os,
                targets,
                t.live(),
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        rt::object!(
            iterator = BytecodeArrayIterator::construct_with_no_gc(
                BytecodeArrayRef::object(&MaglevCompilationUnit::bytecode(provenance.unit)),
                provenance.bytecode_offset.to_int(),
                &raw mut no_gc
            )
        );
        if (*V8_FLAGS.p()).log_colour.to_bool() {
            print_str(os, c"\x1b[0;34m".as_ptr());
        }
        print_str(
            basic_ostream::shl_i32(print___iom_t6(os, setw(4)), BytecodeArrayIterator::current_offset(iterator)),
            c" : ".as_ptr(),
        );
        BytecodeArrayIterator::print_current_bytecode_to(iterator, os);
        print_str(os, c"\n".as_ptr());
        if (*V8_FLAGS.p()).log_colour.to_bool() {
            print_str(os, c"\x1b[m".as_ptr());
        }
    }
}

impl MaglevPrintingVisitor {
    pub unsafe fn process(this: *mut Self, phi: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        if !Self::print_sweepable_dead_phis(this) && is_dead::<Phi>(phi) {
            return ProcessResult::Continue;
        }
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            print_vertical_arrows(
                (*this).os,
                &raw const (*this).targets,
                {
                    SetUsizeAllocator::construct(t.p());
                    t.live()
                },
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_padded_id(
                (*this).os,
                (*this).max_node_id,
                Self::has_regalloc_data(this),
                &raw mut (*phi).base.base,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                0,
            );
        }
        print_str((*this).os, c"φ".as_ptr());
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Tagged => {
                print_str((*this).os, c"ᵀ".as_ptr());
            }
            ValueRepresentation::Int32 => {
                print_str((*this).os, c"ᴵ".as_ptr());
            }
            ValueRepresentation::Uint32 => {
                print_str((*this).os, c"ᵁ".as_ptr());
            }
            ValueRepresentation::Float64 => {
                print_str((*this).os, c"ᶠ".as_ptr());
            }
            ValueRepresentation::HoleyFloat64 => {
                print_str((*this).os, c"ʰᶠ".as_ptr());
            }
            ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                unreachable!();
            }
        }
        if NodeBase::input_count(&raw const (*phi).base.base) == 0 {
            {
                let mut t = rt::room!(Register);
                rt::temp!(t_2, basic_string<i8>);
                print_string(print_str((*this).os, c"ₑ ".as_ptr()), {
                    if Phi::owner(phi).is_valid() {
                        Register::to_string(t_2.p(), {
                            t = Phi::owner(phi);
                            &raw const t
                        });
                    } else {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"VO".as_ptr(), rt::zeroed!(allocator<i8>));
                    }
                    t_2.live()
                });
            }
        } else {
            {
                let mut t = rt::room!(Register);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_str((*this).os, c" ".as_ptr()), {
                        if Phi::owner(phi).is_valid() {
                            Register::to_string(t_2.p(), {
                                t = Phi::owner(phi);
                                &raw const t
                            });
                        } else {
                            <basic_string<i8>>::construct_with_s(t_2.p(), c"VO".as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t_2.live()
                    }),
                    c" (".as_ptr(),
                );
            }
            // Manually walk Phi inputs to print just the node labels, without
            // input locations (which are shown in the predecessor block's gap
            // moves).
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*phi).base.base) {
                if i > 0 {
                    print_str((*this).os, c", ".as_ptr());
                }
                print_print_node_label(
                    (*this).os,
                    &PrintNodeLabel::new(&raw const (*NodeBase::input(&raw mut (*phi).base.base, i).node()).base.base),
                );
                i += 1;
            }
            print_str((*this).os, c")".as_ptr());
        }
        if Self::has_regalloc_data(this) {
            let node_info = ValueNode::regalloc_info(phi as *const ValueNode);
            if ValueNode::is_tagged(phi as *const ValueNode)
                && !(*ValueLocation::operand_mut(RegallocValueNodeInfo::result(node_info))).is_unallocated()
            {
                if ValueNode::decompresses_tagged_result(phi as *const ValueNode) {
                    print_str((*this).os, c" (decompressed)".as_ptr());
                } else {
                    print_str((*this).os, c" (compressed)".as_ptr());
                }
            }
            print_instruction_operand(
                print_str((*this).os, c" → ".as_ptr()),
                ValueLocation::operand_mut(RegallocValueNodeInfo::result(node_info)),
            );
            if (*ValueLocation::operand_mut(RegallocValueNodeInfo::result(node_info))).is_allocated()
                && RegallocValueNodeInfo::is_spilled(node_info)
                && InstructionOperand::ne(
                    &RegallocValueNodeInfo::spill_slot(node_info).base.base,
                    ValueLocation::operand_mut(RegallocValueNodeInfo::result(node_info)),
                )
            {
                print_str(
                    print_instruction_operand(
                        print_str((*this).os, c" (spilled: ".as_ptr()),
                        &RegallocValueNodeInfo::spill_slot(node_info).base.base,
                    ),
                    c")".as_ptr(),
                );
            }
            if RegallocValueNodeInfo::has_valid_live_range(node_info) {
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            basic_ostream::shl_u32(
                                print_str((*this).os, c", live range: [".as_ptr()),
                                RegallocValueNodeInfo::live_range(node_info).start,
                            ),
                            c"-".as_ptr(),
                        ),
                        RegallocValueNodeInfo::live_range(node_info).end,
                    ),
                    c"]".as_ptr(),
                );
            }
        } else if ValueNode::unused_inputs_were_visited(phi as *const ValueNode) {
            // This node is dead, node sweeper will remove it.
            print_str((*this).os, c"🪦".as_ptr());
        } else {
            print_str(
                basic_ostream::shl_i32(
                    print_str((*this).os, c", ".as_ptr()),
                    ValueNode::use_count(phi as *const ValueNode),
                ),
                c" uses".as_ptr(),
            );
        }
        print_str((*this).os, c"\n".as_ptr());
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info),
            max_id_width((*this).max_node_id, 2),
        );
        ProcessResult::Continue
    }

    pub unsafe fn process_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::is_control_node(node) {
            return Self::process_control_node(this, NodeBase::cast::<ControlNode>(node), state);
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(node) {
            return Self::process(this, NodeBase::cast::<Phi>(node), state);
        }
        if NodeBase::is_node(node) {
            return Self::process_node(this, NodeBase::cast::<Node>(node), state);
        }
        unreachable!()
    }
}

pub trait Process<T>: Sized {
    unsafe fn process(this: *mut Self, node: *mut T, state: *const ProcessingState) -> ProcessResult;
}

impl MaglevPrintingVisitor {
    pub unsafe fn process_node(this: *mut Self, node: *mut Node, state: *const ProcessingState) -> ProcessResult {
        let provenance =
            *MaglevGraphLabeller::get_node_provenance(get_current_graph_labeller(), node as *const NodeBase);
        if !provenance.unit.is_null() {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                maybe_print_provenance(
                    (*this).os,
                    {
                        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                        t.live()
                    },
                    provenance,
                    (*this).existing_provenance,
                );
            }
            (*this).existing_provenance = provenance;
        }
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            maybe_print_eager_deopt(
                (*this).os,
                {
                    VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                    t.live()
                },
                node as *mut NodeBase,
                (*this).max_node_id as i32,
            );
        }
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            print_vertical_arrows(
                (*this).os,
                &raw const (*this).targets,
                {
                    SetUsizeAllocator::construct(t.p());
                    t.live()
                },
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_padded_id(
                (*this).os,
                (*this).max_node_id,
                Self::has_regalloc_data(this),
                node as *mut NodeBase,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                0,
            );
        }
        if NodeBase::properties(node as *const NodeBase).is_call() {
            print_str((*this).os, c"🐢 ".as_ptr());
        }
        let line: i32 = if !(*this).counting_stream.is_null() {
            LineCountingStream::current_line((*this).counting_stream)
        } else {
            -1
        };
        print_str(
            print_print_node(
                (*this).os,
                &PrintNode::new(node as *const NodeBase, Self::has_regalloc_data(this), false),
            ),
            c"\n".as_ptr(),
        );
        if !(*this).counting_stream.is_null() {
            MaglevGraphLabeller::set_node_line_number(get_current_graph_labeller(), node as *const NodeBase, line);
        }
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info),
            max_id_width((*this).max_node_id, 2),
        );
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            maybe_print_lazy_deopt_or_exception_handler(
                (*this).os,
                {
                    VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                    t.live()
                },
                node as *mut NodeBase,
                (*this).max_node_id as i32,
            );
        }
        ProcessResult::Continue
    }
}

impl Process<Node> for MaglevPrintingVisitor {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Node, state: *const ProcessingState) -> ProcessResult {
        MaglevPrintingVisitor::process_node(this, node, state)
    }
}

impl MaglevPrintingVisitor {
    pub unsafe fn process_control_node(
        this: *mut Self,
        control_node: *mut ControlNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let provenance =
            *MaglevGraphLabeller::get_node_provenance(get_current_graph_labeller(), control_node as *const NodeBase);
        if !provenance.unit.is_null() {
            {
                rt::temp!(t, VectorBasicBlockPtrAllocator_2);
                maybe_print_provenance(
                    (*this).os,
                    {
                        VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                        t.live()
                    },
                    provenance,
                    (*this).existing_provenance,
                );
            }
            (*this).existing_provenance = provenance;
        }
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            maybe_print_eager_deopt(
                (*this).os,
                {
                    VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                    t.live()
                },
                control_node as *mut NodeBase,
                (*this).max_node_id as i32,
            );
        }
        let mut has_fallthrough = false;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(
                NodeBase::cast::<JumpLoop>(control_node as *mut NodeBase) as *const UnconditionalControlNode
            );
            {
                rt::temp!(t, SetUsizeAllocator);
                let mut t_2 = rt::room!([*mut BasicBlock; 1]);
                rt::temp!(t_3, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    &raw const (*this).targets,
                    {
                        SetUsizeAllocator::construct(t.p());
                        t.live()
                    },
                    {
                        SetBasicBlock::construct_with_il_2(
                            t_3.p(),
                            initializer_list::<*mut BasicBlock> {
                                __begin: {
                                    t_2 = [target];
                                    &raw const t_2
                                } as *const *mut BasicBlock,
                                __size: 1,
                            },
                            rt::zeroed!(less<*mut BasicBlock>),
                        );
                        t_3.live()
                    },
                    true,
                );
            }
            print_str((*this).os, c"◄─".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                print_padded_id(
                    (*this).os,
                    (*this).max_node_id,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    -2,
                );
            }
            replace(
                VectorBasicBlockPtrAllocator_2::begin(&raw mut (*this).targets),
                VectorBasicBlockPtrAllocator_2::end(&raw mut (*this).targets),
                &raw const target,
                &std::ptr::null_mut::<BasicBlock>(),
            );
        } else if NodeBase::is_unconditional_control_node(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(NodeBase::cast::<UnconditionalControlNode>(
                control_node as *mut NodeBase,
            ));
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            has_fallthrough |= !add_target_if_not_next(
                &raw mut (*this).targets,
                target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    &raw const (*this).targets,
                    {
                        SetUsizeAllocator::construct_copy(t.p(), arrows_starting_here);
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_padded_id(
                    (*this).os,
                    (*this).max_node_id,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            if has_fallthrough { c" ".as_ptr() } else { c"─".as_ptr() },
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    0,
                );
            }
        } else if NodeBase::is_branch_control_node(control_node as *const NodeBase) {
            let true_target =
                BranchControlNode::if_true(NodeBase::cast::<BranchControlNode>(control_node as *mut NodeBase));
            let false_target =
                BranchControlNode::if_false(NodeBase::cast::<BranchControlNode>(control_node as *mut NodeBase));
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            has_fallthrough |= !add_target_if_not_next(
                &raw mut (*this).targets,
                false_target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            has_fallthrough |= !add_target_if_not_next(
                &raw mut (*this).targets,
                true_target,
                ProcessingState::next_block(state),
                arrows_starting_here,
            );
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    &raw const (*this).targets,
                    {
                        SetUsizeAllocator::construct_copy(t.p(), arrows_starting_here);
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_padded_id(
                    (*this).os,
                    (*this).max_node_id,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    0,
                );
            }
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_SWITCH as u16 }>(control_node as *const NodeBase) {
            rt::object!(arrows_starting_here = SetUsizeAllocator::construct());
            let mut i: i32 = 0;
            while i < Switch::size(NodeBase::cast::<Switch>(control_node as *mut NodeBase)) {
                let target = Switch::targets(NodeBase::cast::<Switch>(control_node as *mut NodeBase)).offset(i as isize)
                    as *const BasicBlockRef;
                has_fallthrough |= !add_target_if_not_next(
                    &raw mut (*this).targets,
                    BasicBlockRef::block_ptr(target),
                    ProcessingState::next_block(state),
                    arrows_starting_here,
                );
                i += 1;
            }
            if Switch::has_fallthrough(NodeBase::cast::<Switch>(control_node as *mut NodeBase)) {
                let fallthrough_target = Switch::fallthrough(NodeBase::cast::<Switch>(control_node as *mut NodeBase));
                has_fallthrough |= !add_target_if_not_next(
                    &raw mut (*this).targets,
                    fallthrough_target,
                    ProcessingState::next_block(state),
                    arrows_starting_here,
                );
            }
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    &raw const (*this).targets,
                    {
                        SetUsizeAllocator::construct_copy(t.p(), arrows_starting_here);
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_padded_id(
                    (*this).os,
                    (*this).max_node_id,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"─".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    0,
                );
            }
        } else {
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*this).os,
                    &raw const (*this).targets,
                    {
                        SetUsizeAllocator::construct(t.p());
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_padded_id(
                    (*this).os,
                    (*this).max_node_id,
                    Self::has_regalloc_data(this),
                    control_node as *mut NodeBase,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c" ".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    0,
                );
            }
        }
        let line: i32 = if !(*this).counting_stream.is_null() {
            LineCountingStream::current_line((*this).counting_stream)
        } else {
            -1
        };
        print_str(
            print_print_node(
                (*this).os,
                &PrintNode::new(control_node as *const NodeBase, Self::has_regalloc_data(this), false),
            ),
            c"\n".as_ptr(),
        );
        if !(*this).counting_stream.is_null() {
            MaglevGraphLabeller::set_node_line_number(
                get_current_graph_labeller(),
                control_node as *const NodeBase,
                line,
            );
        }
        let mut printed_phis = false;
        if NodeBase::is_unconditional_control_node(control_node as *const NodeBase) {
            let target = UnconditionalControlNode::target(NodeBase::cast::<UnconditionalControlNode>(
                control_node as *mut NodeBase,
            ));
            if BasicBlock::has_phi(target) {
                printed_phis = true;
                {
                    rt::temp!(t, SetUsizeAllocator);
                    rt::temp!(t_2, SetBasicBlock);
                    print_vertical_arrows(
                        (*this).os,
                        &raw const (*this).targets,
                        {
                            SetUsizeAllocator::construct(t.p());
                            t.live()
                        },
                        {
                            SetBasicBlock::construct(t_2.p());
                            t_2.live()
                        },
                        false,
                    );
                }
                print_padding_u32((*this).os, (*this).max_node_id, -1);
                print_str((*this).os, if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() });
                print_str((*this).os, c"  with gap moves:\n".as_ptr());
                let mut pid = BasicBlock::predecessor_id(ProcessingState::block(state));
                let range = BasicBlock::phis(target);
                let mut begin = <ThreadedListBase<Phi>>::begin(range);
                let end = <ThreadedListBase<Phi>>::end(range);
                while !begin.eq(end) {
                    'next: {
                        let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
                        if !Self::print_sweepable_dead_phis(this) && is_dead::<Phi>(phi) {
                            break 'next;
                        }
                        {
                            rt::temp!(t, SetUsizeAllocator);
                            rt::temp!(t_2, SetBasicBlock);
                            print_vertical_arrows(
                                (*this).os,
                                &raw const (*this).targets,
                                {
                                    SetUsizeAllocator::construct(t.p());
                                    t.live()
                                },
                                {
                                    SetBasicBlock::construct(t_2.p());
                                    t_2.live()
                                },
                                false,
                            );
                        }
                        print_padding_u32((*this).os, (*this).max_node_id, -1);
                        print_str((*this).os, if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() });
                        print_str((*this).os, c"    - ".as_ptr());
                        MaglevGraphLabeller::print_input(
                            get_current_graph_labeller(),
                            (*this).os,
                            ConstInput::new(NodeBase::input(&raw mut (*phi).base.base, pid)),
                            Self::has_regalloc_data(this),
                        );
                        print_str(
                            basic_ostream::shl_i32(
                                print_str((*this).os, c" → ".as_ptr()),
                                MaglevGraphLabeller::node_id(get_current_graph_labeller(), &raw const (*phi).base.base),
                            ),
                            c": φ".as_ptr(),
                        );
                        match ValueNode::value_representation(phi as *const ValueNode) {
                            ValueRepresentation::Tagged => {
                                print_str((*this).os, c"ᵀ".as_ptr());
                            }
                            ValueRepresentation::Int32 => {
                                print_str((*this).os, c"ᴵ".as_ptr());
                            }
                            ValueRepresentation::Uint32 => {
                                print_str((*this).os, c"ᵁ".as_ptr());
                            }
                            ValueRepresentation::Float64 => {
                                print_str((*this).os, c"ᶠ".as_ptr());
                            }
                            ValueRepresentation::HoleyFloat64 => {
                                print_str((*this).os, c"ʰᶠ".as_ptr());
                            }
                            ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => {
                                unreachable!();
                            }
                        }
                        {
                            let mut t = rt::room!(Register);
                            rt::temp!(t_2, basic_string<i8>);
                            print_string(print_str((*this).os, c" ".as_ptr()), {
                                if Phi::owner(phi).is_valid() {
                                    Register::to_string(t_2.p(), {
                                        t = Phi::owner(phi);
                                        &raw const t
                                    });
                                } else {
                                    <basic_string<i8>>::construct_with_s(
                                        t_2.p(),
                                        c"VO".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t_2.live()
                            });
                        }
                        if Self::has_regalloc_data(this) {
                            print_instruction_operand(
                                print_str((*this).os, c" ".as_ptr()),
                                ValueLocation::operand_mut(Node::result(phi as *mut Node)),
                            );
                        }
                        print_str((*this).os, c"\n".as_ptr());
                    }
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
                }
                if MergePointInterpreterFrameState::has_register_state(BasicBlock::state(target)) {
                    {
                        rt::temp!(t, SetUsizeAllocator);
                        rt::temp!(t_2, SetBasicBlock);
                        print_vertical_arrows(
                            (*this).os,
                            &raw const (*this).targets,
                            {
                                SetUsizeAllocator::construct(t.p());
                                t.live()
                            },
                            {
                                SetBasicBlock::construct(t_2.p());
                                t_2.live()
                            },
                            false,
                        );
                    }
                    print_padding_u32((*this).os, (*this).max_node_id, -1);
                    print_str((*this).os, if has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() });
                    print_str((*this).os, c"  with register merges:\n".as_ptr());
                    let mut print_register_merges = MaglevPrintingVisitorProcessClosure {
                        pid: &raw mut pid,
                        this_: this,
                        has_fallthrough: &raw mut has_fallthrough,
                    };
                    MergePointRegisterState::for_each_general_register_process_closure(
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
                        &raw mut print_register_merges,
                    );
                    MergePointRegisterState::for_each_double_register_process_closure(
                        MergePointInterpreterFrameState::register_state(BasicBlock::state(target)),
                        &raw mut print_register_merges,
                    );
                }
            }
        }
        {
            rt::temp!(t, VectorBasicBlockPtrAllocator_2);
            maybe_print_lazy_deopt_or_exception_handler(
                (*this).os,
                {
                    VectorBasicBlockPtrAllocator_2::construct_copy(t.p(), &raw const (*this).targets);
                    t.live()
                },
                control_node as *mut NodeBase,
                (*this).max_node_id as i32,
            );
        }
        {
            rt::temp!(t, SetUsizeAllocator);
            rt::temp!(t_2, SetBasicBlock);
            print_vertical_arrows(
                (*this).os,
                &raw const (*this).targets,
                {
                    SetUsizeAllocator::construct(t.p());
                    t.live()
                },
                {
                    SetBasicBlock::construct(t_2.p());
                    t_2.live()
                },
                false,
            );
        }
        if has_fallthrough {
            print_padding_u32((*this).os, (*this).max_node_id, -1);
            if printed_phis {
                print_str((*this).os, c"▼".as_ptr());
            } else {
                print_str((*this).os, c"↓".as_ptr());
            }
        }
        print_str((*this).os, c"\n".as_ptr());
        // TODO(leszeks): Allow MaglevPrintingVisitorOstream to print the arrowhead
        // so that it overlaps the fallthrough arrow.
        MaglevPrintingVisitorOstream::set_padding(
            MaglevPrintingVisitorOstream::cast((*this).os_for_additional_info),
            max_id_width((*this).max_node_id, 2),
        );
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPrintingVisitorProcessClosure {
    pub pid: *mut i32,
    pub this_: *mut MaglevPrintingVisitor,
    pub has_fallthrough: *mut bool,
}

impl MaglevPrintingVisitorProcessClosure {
    #[inline]
    pub unsafe fn call<reg_auto: Copy>(
        this: *const Self,
        reg: reg_auto,
        state: PointerWithPayloadVoidRegisterStateFlags,
    ) where
        reg_auto: RegisterName,
    {
        let mut node = std::ptr::null_mut::<ValueNode>();
        let mut merge = std::ptr::null_mut::<RegisterMerge>();
        if load_merge_state_value_node(state, &raw mut node, &raw mut merge) {
            let source = *RegisterMerge::operand(merge, *(*this).pid as usize);
            {
                rt::temp!(t, SetUsizeAllocator);
                rt::temp!(t_2, SetBasicBlock);
                print_vertical_arrows(
                    (*(*this).this_).os,
                    &raw const (*(*this).this_).targets,
                    {
                        SetUsizeAllocator::construct(t.p());
                        t.live()
                    },
                    {
                        SetBasicBlock::construct(t_2.p());
                        t_2.live()
                    },
                    false,
                );
            }
            print_padding_u32((*(*this).this_).os, (*(*this).this_).max_node_id, -1);
            print_str((*(*this).this_).os, if *(*this).has_fallthrough { c"│".as_ptr() } else { c" ".as_ptr() });
            print_str(
                print_register::<reg_auto>(
                    print_str(
                        print_instruction_operand(
                            print_str((*(*this).this_).os, c"    - ".as_ptr()),
                            &raw const source,
                        ),
                        c" → ".as_ptr(),
                    ),
                    reg,
                ),
                c"\n".as_ptr(),
            );
        }
    }
}

pub unsafe fn print_graph(os: *mut basic_ostream, graph: *mut Graph, phase: MaglevPhase) {
    rt::object!(counting_stream = LineCountingStream::construct(os));
    rt::object!(
        printer =
            GraphProcessor::<MaglevPrintingVisitor>::construct_line_counting_stream(counting_stream, graph, phase)
    );
    GraphProcessor::<MaglevPrintingVisitor>::process_graph_maglev_printing_visitor(printer, graph);
}

pub unsafe fn print_graph_to_file(graph: *mut Graph, phase: MaglevPhase) {
    rt::object!(
        basic_string<i8>,
        func_name =
            <basic_string<i8>>::construct_copy(MaglevCompilationInfo::function_name(Graph::compilation_info(graph)))
    );
    let mut filename = rt::room!(basic_string<i8>);
    get_maglev_graph_filename(
        &raw mut filename,
        func_name,
        MaglevCompilationInfo::optimization_id(Graph::compilation_info(graph)),
    );
    let _filename = rt::guard(&raw mut filename);
    rt::object!(file = basic_ofstream::construct_with_s_string(&raw const filename, ios_base::OUT));
    if basic_ofstream::is_open(file) {
        print_graph(file as *mut basic_ostream, graph, phase);
    } else {
        basic_ostream::shl(
            print_str(
                print_string(print_str(cout.p(), c"Warning: Failed to open file ".as_ptr()), &raw const filename),
                c" for GDB JIT".as_ptr(),
            ),
            Some(endl),
        );
    }
}

impl PrintNode {
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        NodeBase::print_with_os((*this).node, os, (*this).has_regalloc_data, (*this).skip_targets);
    }
}

impl PrintNodeLabel {
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        MaglevGraphLabeller::print_node_label(get_current_graph_labeller(), os, (*this).node, false);
    }
}

impl BasicBlock {
    /// For GDB: Print any basic block with `print bb->Print()`.
    pub unsafe fn print(this: *const Self) {
        print_str(cout.p(), c"Block".as_ptr());
        if Self::is_loop(this) {
            if MergePointInterpreterFrameState::is_loop_with_peeled_iteration(Self::state(this)) {
                print_str(cout.p(), c" (peeled loop)".as_ptr());
            } else if Self::has_state(this) && MergePointInterpreterFrameState::is_resumable_loop(Self::state(this)) {
                print_str(cout.p(), c" (resumable loop)".as_ptr());
            } else {
                print_str(cout.p(), c" (loop header)".as_ptr());
            }
        } else if Self::is_exception_handler_block(this) {
            print_str(cout.p(), c" (exception handler)".as_ptr());
        }
        print_str(cout.p(), c"\n".as_ptr());
        for node in rt::values(
            ZoneVector::<*mut Node>::begin_const(&raw const (*this).nodes),
            ZoneVector::<*mut Node>::end_const(&raw const (*this).nodes),
        ) {
            NodeBase::print(node as *const NodeBase);
        }
        if !(*this).control_node.is_null() {
            NodeBase::print((*this).control_node as *const NodeBase);
        } else {
            print_str(cout.p(), c" (missing control node)\n".as_ptr());
        }
    }
}
