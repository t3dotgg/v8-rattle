//! What the code that Torque writes (`crate::torque_generated`) is made of. Each macro and each builtin is a function that builds a part of a graph
//! with V8's CodeAssembler. `src/builtins/torque-runtime.h` is the half of this that knows CodeAssembler.
use crate::src::builtins::torque_runtime as cxx;

pub use crate::builtin_definitions::builtin;
/// What each builtin is a method of.
pub use crate::src::builtins::builtins::Generate;
/// V8's functions and constants for this code.
pub use crate::gen_::torque_generated::torque_border as border;
pub use crate::src::compiler::code_assembler::{CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable};
pub use cxx::{Block, Handler};

pub type Node = *mut crate::src::compiler::node::Node;
/// No node: a value that isn't set yet, or no context for a call.
pub const NONE: Node = core::ptr::null_mut();
/// A string for C++.
pub type Str = *const i8;

/// The representations of phis and variables, in the order that torque-runtime.cc knows.
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Rep {
    Word32,
    Word64,
    TaggedSigned,
    TaggedPointer,
    Tagged,
    Float32,
    Float64,
    Simd128,
}

/// A phi of a block, and where its node goes.
pub struct Phi {
    representation: Rep,
    to: *mut Node,
}

pub fn phi(representation: Rep, to: *mut Node) -> Phi { Phi { representation, to } }

/// In the number of a block's phis: the block is deferred, which means that it runs seldom.
pub const D: usize = 1 << 32;

/// A macro or a builtin while its part of the graph is made.
pub struct Assembler {
    function: *mut cxx::Function,
}

impl Assembler {
    pub unsafe fn of_macro(state: *mut CodeAssemblerState) -> Self { Assembler { function: cxx::Begin(state, true) } }

    pub unsafe fn of_constant(state: *mut CodeAssemblerState) -> Self {
        Assembler { function: cxx::Begin(state, false) }
    }

    pub unsafe fn of_builtin(state: *mut CodeAssemblerState, builtin: i32, name: Str, file: Str, line: isize) -> Self {
        cxx::BeginBuiltin(state, builtin, name, file, line);
        Assembler { function: cxx::Begin(state, false) }
    }

    // Labels.

    /// One block for each number of phis, or that and `D`.
    pub unsafe fn blocks<const COUNT: usize>(&self, phis: [usize; COUNT]) -> [*mut Block; COUNT] {
        let mut blocks = [core::ptr::null_mut(); COUNT];
        for i in 0..COUNT {
            blocks[i] = cxx::NewBlock(self.function, phis[i] & (D - 1), phis[i] & D != 0);
        }
        blocks
    }

    pub unsafe fn goto(&self, block: *mut Block, values: &[Node]) {
        cxx::Goto(self.function, block, values.as_ptr(), values.len())
    }

    pub unsafe fn branch(
        &self,
        condition: Node,
        if_true: *mut Block,
        true_values: &[Node],
        if_false: *mut Block,
        false_values: &[Node],
    ) {
        cxx::Branch(
            self.function,
            condition,
            if_true,
            true_values.as_ptr(),
            true_values.len(),
            if_false,
            false_values.as_ptr(),
            false_values.len(),
        )
    }

    /// Goes on in that block. False if nothing jumps there: then there is no code for it.
    pub unsafe fn bind(&self, block: *mut Block, phis: &[Phi]) -> bool {
        let representations: Vec<u8> = phis.iter().map(|it| it.representation as u8).collect();
        let mut nodes = vec![NONE; phis.len()];
        if !cxx::Bind(self.function, block, representations.as_ptr(), nodes.as_mut_ptr(), phis.len()) {
            return false;
        }
        for (phi, node) in phis.iter().zip(nodes) {
            if !node.is_null() {
                *phi.to = node;
            }
        }
        true
    }

    pub unsafe fn label(&self) -> *mut CodeAssemblerLabel { cxx::NewLabel(self.function) }

    pub unsafe fn goto_label(&self, label: *mut CodeAssemblerLabel) { cxx::GotoLabel(self.function, label) }

    pub unsafe fn bind_label(&self, label: *mut CodeAssemblerLabel) -> bool { cxx::BindLabel(self.function, label) }

    pub unsafe fn variable(&self, representation: Rep) -> Variable {
        Variable { variable: cxx::NewVariable(self.function, representation as u8) }
    }

    // Exceptions.

    pub unsafe fn handler(&self) -> *mut Handler { cxx::NewHandler(self.function) }

    /// Calls that throw go to `handler` while the result lives.
    pub unsafe fn catch(&self, handler: *mut Handler) -> Catch {
        cxx::PushHandler(self.function, handler);
        Catch { function: self.function }
    }

    /// Goes on in the handler, with the exception.
    pub unsafe fn bind_handler(&self, handler: *mut Handler) -> Node { cxx::BindHandler(self.function, handler) }

    // Parameters.

    pub unsafe fn parameter(&self, index: isize) -> Node { cxx::Parameter(self.function, index) }

    pub unsafe fn js_context(&self) -> Node { cxx::JSContext(self.function) }

    pub unsafe fn js_new_target(&self) -> Node { cxx::JSNewTarget(self.function) }

    pub unsafe fn js_target(&self) -> Node { cxx::JSTarget(self.function) }

    pub unsafe fn js_receiver(&self) -> Node { cxx::JSReceiver(self.function) }

    /// For a builtin that takes any number of them.
    pub unsafe fn arguments(&self) -> Arguments {
        let [frame, base, length, actual_count] = nodes(|to| cxx::GetArguments(self.function, to));
        Arguments { function: self.function, frame, base, length, actual_count }
    }

    // Calls. The first argument is the context, or `NONE`.

    pub unsafe fn call_builtin(&self, builtin: i32, arguments: &[Node]) -> Node {
        cxx::CallBuiltin(self.function, builtin, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn call_builtin_void(&self, builtin: i32, arguments: &[Node]) {
        cxx::CallBuiltinVoid(self.function, builtin, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn tail_call_builtin(&self, builtin: i32, arguments: &[Node]) {
        cxx::TailCallBuiltin(self.function, builtin, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn tail_call_js_builtin(&self, builtin: i32, arguments: &[Node]) {
        cxx::TailCallJSBuiltin(self.function, builtin, arguments.as_ptr(), arguments.len())
    }

    /// `kind` is Torque's number for the type of the pointer.
    pub unsafe fn call_builtin_pointer(&self, kind: isize, target: Node, arguments: &[Node]) -> Node {
        cxx::CallBuiltinPointer(self.function, kind, target, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn call_runtime(&self, function: isize, arguments: &[Node]) -> Node {
        cxx::CallRuntime(self.function, function, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn tail_call_runtime(&self, function: isize, arguments: &[Node]) {
        cxx::TailCallRuntime(self.function, function, arguments.as_ptr(), arguments.len())
    }

    pub unsafe fn projection(&self, index: isize, pair: Node) -> Node { cxx::Projection(self.function, index, pair) }

    pub unsafe fn return_(&self, values: &[Node]) { cxx::Return(self.function, values.as_ptr(), values.len()) }

    // Constants.

    pub unsafe fn smi_constant(&self, value: isize) -> Node { cxx::SmiConstant(self.function, value) }

    pub unsafe fn number_constant(&self, value: f64) -> Node { cxx::NumberConstant(self.function, value) }

    pub unsafe fn string_constant(&self, value: Str) -> Node { cxx::StringConstant(self.function, value) }

    pub unsafe fn int_ptr_constant(&self, value: isize) -> Node { cxx::IntPtrConstant(self.function, value) }

    pub unsafe fn uint_ptr_constant(&self, value: isize) -> Node { cxx::UintPtrConstant(self.function, value) }

    pub unsafe fn int32_constant(&self, value: isize) -> Node { cxx::Int32Constant(self.function, value) }

    pub unsafe fn uint32_constant(&self, value: isize) -> Node { cxx::Uint32Constant(self.function, value) }

    pub unsafe fn int64_constant(&self, value: isize) -> Node { cxx::Int64Constant(self.function, value) }

    pub unsafe fn uint64_constant(&self, value: isize) -> Node { cxx::Uint64Constant(self.function, value) }

    pub unsafe fn bool_constant(&self, value: bool) -> Node { cxx::BoolConstant(self.function, value) }

    // Bit fields of `size` bits at `shift`. "word32" is a word of 32 bits, "word" one of a pointer's size. If two are named, the first is the field's.

    pub unsafe fn decode_word32(&self, shift: isize, size: isize, word: Node) -> Node {
        cxx::DecodeWord32(self.function, shift, size, word)
    }

    pub unsafe fn decode_word(&self, shift: isize, size: isize, word: Node) -> Node {
        cxx::DecodeWord(self.function, shift, size, word)
    }

    pub unsafe fn decode_word32_from_word(&self, shift: isize, size: isize, word: Node) -> Node {
        cxx::DecodeWord32FromWord(self.function, shift, size, word)
    }

    pub unsafe fn decode_word_from_word32(&self, shift: isize, size: isize, word: Node) -> Node {
        cxx::DecodeWordFromWord32(self.function, shift, size, word)
    }

    pub unsafe fn update_word32(
        &self,
        shift: isize,
        size: isize,
        word: Node,
        value: Node,
        starts_as_zero: bool,
    ) -> Node {
        cxx::UpdateWord32(self.function, shift, size, word, value, starts_as_zero)
    }

    pub unsafe fn update_word(&self, shift: isize, size: isize, word: Node, value: Node, starts_as_zero: bool) -> Node {
        cxx::UpdateWord(self.function, shift, size, word, value, starts_as_zero)
    }

    pub unsafe fn update_word32_in_word(
        &self,
        shift: isize,
        size: isize,
        word: Node,
        value: Node,
        starts_as_zero: bool,
    ) -> Node {
        cxx::UpdateWord32InWord(self.function, shift, size, word, value, starts_as_zero)
    }

    pub unsafe fn update_word_in_word32(
        &self,
        shift: isize,
        size: isize,
        word: Node,
        value: Node,
        starts_as_zero: bool,
    ) -> Node {
        cxx::UpdateWordInWord32(self.function, shift, size, word, value, starts_as_zero)
    }

    pub unsafe fn bitcast_smi_to_word(&self, smi: Node) -> Node { cxx::BitcastSmiToWord(self.function, smi) }

    pub unsafe fn bitcast_word_to_smi(&self, word: Node) -> Node { cxx::BitcastWordToSmi(self.function, word) }

    // Stops.

    pub unsafe fn unreachable(&self) { cxx::Unreachable(self.function) }

    pub unsafe fn debug_break(&self) { cxx::DebugBreak(self.function) }

    pub unsafe fn print_error(&self, message: Str) { cxx::PrintError(self.function, message) }

    pub unsafe fn fail_assert(&self, message: Str, file: Str, line: isize) {
        cxx::FailAssert(self.function, message, file, line)
    }

    pub unsafe fn set_source_position(&self, file: Str, line: isize) {
        cxx::SetSourcePosition(self.function, file, line)
    }
}

impl Drop for Assembler {
    fn drop(&mut self) { unsafe { cxx::End(self.function) } }
}

pub struct Catch {
    function: *mut cxx::Function,
}

impl Drop for Catch {
    fn drop(&mut self) { unsafe { cxx::PopHandler(self.function) } }
}

pub unsafe fn is_handler_used(handler: *mut Handler) -> bool { cxx::IsHandlerUsed(handler) }

/// The arguments of a builtin that takes any number of them, as Torque's struct `Arguments` has them.
pub struct Arguments {
    function: *mut cxx::Function,
    pub frame: Node,
    pub base: Node,
    pub length: Node,
    pub actual_count: Node,
}

impl Arguments {
    pub unsafe fn receiver(&self) -> Node { cxx::GetArgumentsReceiver(self.function) }

    pub unsafe fn pop_and_return(&self, value: Node) { cxx::PopAndReturn(self.function, value) }
}

/// What a label of another function gives to the code behind it.
pub struct Variable {
    variable: *mut CodeAssemblerVariable,
}

impl Variable {
    pub unsafe fn value(&self) -> Node { cxx::GetValue(self.variable) }

    pub fn p(&self) -> *mut CodeAssemblerVariable { self.variable }
}

impl Drop for Variable {
    fn drop(&mut self) { unsafe { cxx::DeleteVariable(self.variable) } }
}

pub unsafe fn set(variable: *mut CodeAssemblerVariable, value: Node) { cxx::SetValue(variable, value) }

/// The nodes that a function of C++ writes, which can't return an array.
pub unsafe fn nodes<const COUNT: usize>(write: impl FnOnce(*mut Node)) -> [Node; COUNT] {
    let mut nodes = [NONE; COUNT];
    write(nodes.as_mut_ptr());
    nodes
}

/// The same for C++ that calls us.
pub unsafe fn set_nodes<const COUNT: usize>(to: *mut Node, nodes: [Node; COUNT]) {
    to.cast::<[Node; COUNT]>().write(nodes)
}

/// A node that is made only where somebody needs it.
pub type Lazy = *const cxx::LazyNode;
pub const NOT_LAZY: Lazy = core::ptr::null();

#[repr(C)]
struct Closure<F> {
    node: cxx::LazyNode,
    make: F,
}

unsafe fn run<F: Fn() -> Node>(node: *const cxx::LazyNode) -> Node { ((*node.cast::<Closure<F>>()).make)() }

/// `make` makes the node. This stays until the process ends, since it's small, and rare.
pub fn lazy<F: Fn() -> Node>(make: F) -> Lazy {
    let closure: *mut Closure<F> = Box::leak(Box::new(Closure { node: cxx::LazyNode { run: Some(run::<F>) }, make }));
    closure.cast()
}
