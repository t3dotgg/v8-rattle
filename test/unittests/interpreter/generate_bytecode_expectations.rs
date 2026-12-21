// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/generate-bytecode-expectations.cc

use crate::copies::lib::istream::istream;
use crate::imports::{cerr, cin, cout, strcmp, strncmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::filesystem::{path, print_path};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::istreambuf_iterator;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{eq, string};
use crate::lib::vector::vector;
use crate::src::base::logging::{check, fatal, v8_fatal};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, collect_golden_files,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub static GOLDEN_FILES_PATH: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"test/unittests/interpreter/bytecode_expectations/".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProgramOptions {
    pub parsing_failed: bool,
    pub print_help: bool,
    pub read_raw_js_snippet: bool,
    pub read_from_stdin: bool,
    pub rebaseline: bool,
    pub check_baseline: bool,
    pub verbose: bool,
    pub header_options: BytecodeExpectationsHeaderOptions,
    pub input_filenames: vector<path, allocator<path>>,
    pub output_filename: string,
}

impl ProgramOptions {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            parsing_failed: other.parsing_failed,
            print_help: other.print_help,
            read_raw_js_snippet: other.read_raw_js_snippet,
            read_from_stdin: other.read_from_stdin,
            rebaseline: other.rebaseline,
            check_baseline: other.check_baseline,
            verbose: other.verbose,
            header_options: BytecodeExpectationsHeaderOptions::new_copy(other.header_options.p()),
            input_filenames: vector::new_copy_vector(other.input_filenames.p()),
            output_filename: string::new_copy(other.output_filename.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.output_filename.destroy();
        self.input_filenames.destroy_2();
        self.header_options.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            parsing_failed: false,
            print_help: false,
            read_raw_js_snippet: false,
            read_from_stdin: false,
            rebaseline: false,
            check_baseline: false,
            verbose: false,
            header_options: BytecodeExpectationsHeaderOptions::new(),
            input_filenames: vector::new(),
            output_filename: string::new(),
        }
    }

    #[inline]
    pub unsafe fn print_help(&self) -> bool { self.print_help }

    #[inline]
    pub unsafe fn read_raw_js_snippet(&self) -> bool { self.read_raw_js_snippet }

    #[inline]
    pub unsafe fn read_from_stdin(&self) -> bool { self.read_from_stdin }

    #[inline]
    pub unsafe fn write_to_stdout(&self) -> bool { self.output_filename.empty() && !self.rebaseline }

    #[inline]
    pub unsafe fn rebaseline(&self) -> bool { self.rebaseline }

    #[inline]
    pub unsafe fn check_baseline(&self) -> bool { self.check_baseline }

    #[inline]
    pub unsafe fn baseline(&self) -> bool { self.rebaseline || self.check_baseline }

    #[inline]
    pub unsafe fn wrap(&self) -> bool { self.header_options.wrap }

    #[inline]
    pub unsafe fn module(&self) -> bool { self.header_options.module }

    #[inline]
    pub unsafe fn top_level(&self) -> bool { self.header_options.top_level }

    #[inline]
    pub unsafe fn verbose(&self) -> bool { self.verbose }

    #[inline]
    pub unsafe fn extra_flags(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.header_options.extra_flags.p());
    }

    #[inline]
    pub unsafe fn suppress_runtime_errors(&self) -> bool { self.baseline() && !self.verbose }

    #[inline]
    pub unsafe fn input_filenames(&self, ret: Ptr<vector<path, allocator<path>>>) {
        *ret.m() = vector::new_copy_vector(self.input_filenames.p());
    }

    #[inline]
    pub unsafe fn output_filename(&self, ret: Ptr<string>) { *ret.m() = string::new_copy(self.output_filename.p()); }

    #[inline]
    pub unsafe fn test_function_name(&self, ret: Ptr<string>) {
        *ret.m() = string::new_copy(self.header_options.test_function_name.p());
    }

    #[inline]
    pub unsafe fn header_options(&self) -> Ptr<BytecodeExpectationsHeaderOptions> { self.header_options.p() }
}

impl rt::Destroy for ProgramOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProgramOptions) { ProgramOptions::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InitializationScope {
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    pub allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub isolate: Ptr<Isolate>,
}

impl V8InitializationScope {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
}

impl rt::Destroy for V8InitializationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8InitializationScope) { V8InitializationScope::destroy(&*this) }
}

pub unsafe fn boolean_to_string(value: bool) -> Ptr<i8> { if value { c"yes".p() } else { c"no".p() } }

impl ProgramOptions {
    pub unsafe fn from_command_line(ret: Ptr<Self>, argc: i32, argv: Ptr<Ptr<i8>>) {
        *ret.m() = Self::new();
        let _options = rt::guard(ret);
        for i in 1..argc {
            if strcmp((*argv.offset(i as isize)).raw(), c"--help".as_ptr()) != 0 {
                if strcmp((*argv.offset(i as isize)).raw(), c"--raw-js".as_ptr()) == 0 {
                    ret.m().read_raw_js_snippet = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--stdin".as_ptr()) == 0 {
                    ret.m().read_from_stdin = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--rebaseline".as_ptr()) == 0 {
                    ret.m().rebaseline = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--check-baseline".as_ptr()) == 0 {
                    ret.m().check_baseline = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--no-wrap".as_ptr()) == 0 {
                    ret.m().header_options.wrap = false;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--module".as_ptr()) == 0 {
                    ret.m().header_options.module = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--top-level".as_ptr()) == 0 {
                    ret.m().header_options.top_level = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--print-callee".as_ptr()) == 0 {
                    ret.m().header_options.print_callee = true;
                } else if strcmp((*argv.offset(i as isize)).raw(), c"--verbose".as_ptr()) == 0 {
                    ret.m().verbose = true;
                } else if strncmp((*argv.offset(i as isize)).raw(), c"--output=".as_ptr(), 9) == 0 {
                    ret.output_filename.assign_str_2((*argv.offset(i as isize)).add(9));
                } else if strncmp((*argv.offset(i as isize)).raw(), c"--test-function-name=".as_ptr(), 21) == 0 {
                    ret.header_options.test_function_name.assign_str_2((*argv.offset(i as isize)).add(21));
                } else if strncmp((*argv.offset(i as isize)).raw(), c"--".as_ptr(), 2) != 0 {
                    // It doesn't start with --
                    rt::object!(path, t = path::construct::<Ptr<i8>, Ptr<i8>>(*argv.offset(i as isize)));
                    ret.input_filenames.push_back_move_2(t);
                } else {
                    fatal!(c"Unknown option: %s".p(), *argv.offset(i as isize));
                }
            }
        }
        if ret.rebaseline() && ret.check_baseline() {
            fatal!(c"Can't check baseline and rebaseline at the same time.");
        }
        if (ret.check_baseline || ret.rebaseline) && ret.input_filenames.empty() {
            if ret.verbose {
                print_i8(
                    print_str(print_str(cout.p(), c"Looking for golden files in ".p()), *GOLDEN_FILES_PATH.p()),
                    b'\n' as i8,
                );
            }
            rt::object!(vector<path, allocator<path>>, t = collect_golden_files(*GOLDEN_FILES_PATH.p()));
            ret.input_filenames.assign_move_move(t);
        }
        core::mem::forget(_options);
    }

    pub unsafe fn validate(&self) -> bool {
        if self.parsing_failed {
            return false;
        }
        if self.print_help {
            return true;
        }
        if !self.read_from_stdin && self.input_filenames.empty() {
            fatal!(c"No input file specified.");
        }
        if self.read_from_stdin && !self.input_filenames.empty() {
            fatal!(c"Reading from stdin, but input files supplied.");
        }
        if self.baseline() && self.read_raw_js_snippet {
            fatal!(c"Cannot use --rebaseline or --check-baseline on a raw JS snippet.");
        }
        if self.baseline() && !self.output_filename.empty() {
            fatal!(c"Output file cannot be specified together with --rebaseline or --check-baseline.");
        }
        if self.baseline() && self.read_from_stdin {
            fatal!(c"Cannot --rebaseline or --check-baseline when input is --stdin.");
        }
        if self.input_filenames.size() > 1 && !self.baseline() && !self.read_raw_js_snippet() {
            fatal!(c"Multiple input files, but no --rebaseline, --check-baseline or --raw-js specified.");
        }
        if self.top_level() && {
            rt::object!(string, t = self.test_function_name());
            !t.empty()
        } {
            fatal!(c"Test function name specified while processing top level code.");
        }
        if self.module() && (!self.top_level() || self.wrap()) {
            fatal!(c"The flag --module currently requires --top-level and --no-wrap.");
        }
        true
    }

    pub unsafe fn update_from_header(&self, parser: Ptr<BytecodeExpectationsParser>) {
        rt::object!(BytecodeExpectationsHeaderOptions, t = parser.parse_header());
        self.header_options.assign_move(t);
    }

    pub unsafe fn print_header(&self, stream: Ptr<ostream>) {
        print_str(
            print_str(print_str(stream, c"---".p()), c"\nwrap: ".p()),
            boolean_to_string(self.header_options.wrap),
        );
        if !self.header_options.test_function_name.empty() {
            print_string(print_str(stream, c"\ntest function name: ".p()), self.header_options.test_function_name.p());
        }
        if self.header_options.module {
            print_str(stream, c"\nmodule: yes".p());
        }
        if self.header_options.top_level {
            print_str(stream, c"\ntop level: yes".p());
        }
        if self.header_options.print_callee {
            print_str(stream, c"\nprint callee: yes".p());
        }
        if !self.header_options.extra_flags.empty() {
            print_string(print_str(stream, c"\nextra flags: ".p()), self.header_options.extra_flags.p());
        }
        print_str(stream, c"\n\n".p());
    }
}

impl V8InitializationScope {
    pub unsafe fn new(exec_path: Ptr<i8>) -> Self {
        let mut this = Self {
            platform: new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ),
            allocator: unique_ptr::new(),
            isolate: Ptr::null(),
        };
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.enable_lazy_source_positions.set(false);
        V8_FLAGS.function_context_cells.set(false);
        // The bytecode expectations printer changes flags; this is not security
        // relevant, allow this.
        V8_FLAGS.freeze_flags_after_init.set(false);
        check!(
            V8::initialize_icu_default_location(exec_path, Ptr::null()),
            c"v8::V8::InitializeICUDefaultLocation(exec_path)"
        );
        V8::initialize_external_startup_data(exec_path);
        V8::initialize_platform(this.platform.get());
        V8::initialize();
        rt::object!(create_params = CreateParams::construct());
        this.allocator.reset::<(), (), (), ()>(ArrayBufferAllocator::new_default_allocator());
        create_params.m().array_buffer_allocator = this.allocator.get();
        this.isolate = Isolate::make(create_params);
        this
    }

    pub unsafe fn destroy(&self) {
        self.isolate.dispose();
        V8::dispose();
        V8::dispose_platform();
        self.allocator.destroy::<(), (), (), ()>();
        self.platform.destroy::<(), (), (), ()>();
    }
}

pub unsafe fn read_raw_js_snippet(ret: Ptr<string>, stream: Ptr<istream>) {
    rt::object!(body_buffer = stringstream::construct());
    rt::check!(
        !rt::virtual_base::<ostream, ios>(
            body_buffer
                .cast::<u8>()
                .add(offset_of!(stringstream, vptr_16))
                .cast::<ostream>()
                .shl_streambuf(rt::virtual_base::<istream, ios>(stream, -3).rdbuf()),
            -3
        )
        .not(),
        v8_fatal,
        c"body_buffer << stream->rdbuf()"
    );
    body_buffer.str(ret);
}

pub unsafe fn extract_snippets(
    snippet_list: Ptr<vector<string, allocator<string>>>,
    parser: Ptr<BytecodeExpectationsParser>,
) {
    rt::scoped!(string, snippet = string::new());
    let mut line: i32 = 0;
    while parser.read_next_snippet(snippet.p(), line.p()) {
        snippet_list.push_back_copy_3(snippet.p());
    }
}

pub unsafe fn generate_expectations_file(
    stream: Ptr<ostream>,
    snippet_list: Ptr<vector<string, allocator<string>>>,
    platform: Ptr<V8InitializationScope>,
    options: Ptr<ProgramOptions>,
) {
    rt::object!(save_flags = SaveFlags::construct());
    let _isolate_scope = rt::scoped(IsolateScope::new(platform.isolate()));
    let _handle_scope = rt::scoped(HandleScope::new(platform.isolate()));
    let context = Context::make(
        platform.isolate(),
        Ptr::null(),
        MaybeLocal::new(),
        MaybeLocal::new(),
        DeserializeInternalFieldsCallback::new(None, Ptr::null()),
        Ptr::null(),
        DeserializeContextDataCallback::new(None, Ptr::null()),
        DeserializeAPIWrapperCallback::new(None, Ptr::null()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    if {
        rt::object!(string, t = options.extra_flags());
        !t.empty()
    } {
        rt::object!(string, t = options.extra_flags());
        let a = t.c_str();
        rt::object!(string, t_2 = options.extra_flags());
        V8::set_flags_from_string_with_length(a, t_2.length());
    }
    rt::scoped!(BytecodeExpectationsPrinter, printer = BytecodeExpectationsPrinter::new(platform.isolate()));
    printer.set_options(options.header_options());
    print_str(stream, c"#\n# Autogenerated by generate-bytecode-expectations.\n#\n\n".p());
    options.print_header(stream);
    for snippet in rt::each(snippet_list.begin().__i, snippet_list.end().__i) {
        print_str(stream, c"---".p()).shl(Some(endl_plain));
        printer.print_expectation(stream, snippet);
    }
}

pub unsafe fn write_expectations_file(
    snippet_list: Ptr<vector<string, allocator<string>>>,
    platform: Ptr<V8InitializationScope>,
    options: Ptr<ProgramOptions>,
    output_filename: Ptr<path>,
) -> bool {
    rt::object!(output_file_handle = ofstream::construct());
    if !options.write_to_stdout() {
        output_file_handle.open(output_filename, ios_base::BINARY);
        if !output_file_handle.is_open() {
            fatal!(c"Could not open %s for writing.".p(), output_filename.c_str());
        }
    }
    let output_stream: Ptr<ostream> = if options.write_to_stdout() { cout.p() } else { output_file_handle.cast() };
    generate_expectations_file(output_stream, snippet_list, platform, options);
    true
}

pub unsafe fn write_expectations_to_string(
    ret: Ptr<string>,
    snippet_list: Ptr<vector<string, allocator<string>>>,
    platform: Ptr<V8InitializationScope>,
    options: Ptr<ProgramOptions>,
) {
    rt::object!(output_string = stringstream::construct());
    generate_expectations_file(
        output_string.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        snippet_list,
        platform,
        options,
    );
    output_string.str(ret);
}

pub unsafe fn print_message(message: Local<Message>, p2: Local<Value>) {
    let a = print_str(cerr.p(), c"INFO: ".p());
    rt::object!(t = Utf8Value::construct(Isolate::get_current(), Local::from_local(message.get())));
    print_i8(print_str(a, (*t).deref_mut()), b'\n' as i8);
}

pub unsafe fn print_message_plain(p0: usize, p1: usize) { print_message(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn discard_message_plain(p0: usize, p1: usize) { discard_message(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn discard_message(p1: Local<Message>, p2: Local<Value>) {}

pub unsafe fn print_usage(exec_path: Ptr<i8>) {
    print_str(print_str(print_str(cerr.p(), c"\nUsage: ".p()), exec_path), c" [OPTIONS]... [INPUT FILES]...\n\nOptions:\n  --help        Print this help message.\n  --verbose     Emit messages about the progress of the tool.\n  --raw-js      Read raw JavaScript, instead of the output format.\n  --stdin       Read from standard input instead of file.\n  --rebaseline  Rebaseline input snippet file.\n  --check-baseline   Checks the current baseline is valid.\n  --no-wrap     Do not wrap the snippet in a function.\n  --print-callee     Print bytecode of callee, function should return arguments.callee.\n  --module      Compile as JavaScript module.\n  --test-function-name=foo  Specify the name of the test function.\n  --top-level   Process top level code, not the top-level function.\n  --output=file.name\n      Specify the output file. If not specified, output goes to stdout.\n  --pool-type=(number|string|mixed)\n      Specify the type of the entries in the constant pool (default: mixed).\n\nWhen using --rebaseline or --check-baseline, flags --no-wrap,\n--test-function-name and --pool-type will be overridden by the\noptions specified in the input file header.\n\nEach raw JavaScript file is interpreted as a single snippet.\n\nThis tool is intended as a help in writing tests.\nPlease, DO NOT blindly copy and paste the output into the test suite.\n".p());
}

pub unsafe fn check_baseline_expectations(
    input_filename: Ptr<path>,
    snippet_list: Ptr<vector<string, allocator<string>>>,
    platform: Ptr<V8InitializationScope>,
    options: Ptr<ProgramOptions>,
) -> bool {
    rt::object!(string, actual = write_expectations_to_string(snippet_list, platform, options));
    rt::object!(input_stream = ifstream::construct(input_filename, ios_base::IN));
    if !input_stream.is_open() {
        fatal!(c"Could not open %s for reading.".p(), input_filename.c_str());
    }
    let mut check_failed = false;
    rt::scoped!(
        string,
        expected = string::with_first(
            istreambuf_iterator::from_istream(input_stream.cast()),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if !eq(expected.p(), actual) {
        print_path(print_str(cerr.p(), c"Mismatch: ".p()), input_filename);
        check_failed = true;
        if expected.size() != actual.size() {
            print_str(
                print_str(
                    print_str(cerr.p(), c"  Expected size (".p()).shl_usize(expected.size()),
                    c") != actual size (".p(),
                )
                .shl_usize(actual.size()),
                c")".p(),
            );
        }
        let mut line: i32 = 1;
        let mut i: usize = 0;
        while i < expected.size().min(actual.size()) {
            if *expected.index_mut(i) != *actual.index_mut(i) {
                // Find the start of the line that has the mismatch carefully
                // handling the case where it's the first line that mismatches.
                let mut start: usize = if *expected.index_mut(i) as u8 != b'\n' {
                    expected.rfind_str(c"\n".p(), i)
                } else {
                    actual.rfind_str(c"\n".p(), i)
                };
                if start == usize::MAX {
                    start = 0;
                } else {
                    start = start.wrapping_add(1);
                }
                // If there is no new line, then these two lines will consume the
                // remaining characters in the string, because npos - start will
                // always be longer than the string itself.
                rt::object!(string, mut expected_line = expected.substr(start, expected.find_str(c"\n".p(), i).wrapping_sub(start)));
                rt::object!(string, mut actual_line = actual.substr(start, actual.find_str(c"\n".p(), i).wrapping_sub(start)));
                print_str(print_str(cerr.p(), c"  First mismatch on line ".p()).shl_i32(line), c")".p());
                print_str(print_string(print_str(cerr.p(), c"    Expected : '".p()), expected_line.p()), c"'".p());
                print_str(print_string(print_str(cerr.p(), c"    Actual   : '".p()), actual_line.p()), c"'".p());
                break;
            }
            if *expected.index_mut(i) as u8 == b'\n' {
                line = line.wrapping_add(1);
            }
            i += 1;
        }
    }
    check_failed
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    rt::object!(options = ProgramOptions::from_command_line(argc, argv));
    if !options.validate() || options.print_help() {
        print_usage(*argv.add(0));
        return if options.print_help() { 0 } else { 1 };
    }
    rt::scoped!(V8InitializationScope, platform = V8InitializationScope::new(*argv.add(0)));
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(platform.isolate()));
        platform.isolate().add_message_listener(
            if options.suppress_runtime_errors() { Some(discard_message_plain) } else { Some(print_message_plain) },
            Local::new(),
        );
    }
    rt::scoped!(vector<string, allocator<string>>, snippet_list = vector::<string, allocator<string>>::new());
    if options.read_from_stdin() {
        // Rebaseline will never get here, so we will always take the
        // generate_expectations_file at the end of this function.
        rt::dcheck!(!options.rebaseline() && !options.check_baseline());
        if options.read_raw_js_snippet() {
            rt::object!(string, t = read_raw_js_snippet(cin.p()));
            snippet_list.push_back(t);
        } else {
            let mut parser = BytecodeExpectationsParser::new(cin.p());
            extract_snippets(snippet_list.p(), parser.p());
        }
    } else {
        let mut check_failed = false;
        {
            rt::object!(vector<path, allocator<path>>, mut range = options.input_filenames());
            for input_filename in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if options.verbose() {
                    print_i8(print_path(print_str(cerr.p(), c"Processing ".p()), input_filename), b'\n' as i8);
                }
                rt::object!(input_stream = ifstream::construct(input_filename, ios_base::IN));
                if !input_stream.is_open() {
                    fatal!(c"Could not open %s for reading.".p(), input_filename.c_str());
                }
                let mut parser = BytecodeExpectationsParser::new(input_stream.cast());
                rt::scoped!(ProgramOptions, updated_options = ProgramOptions::new_copy(options));
                if options.baseline() {
                    updated_options.update_from_header(parser.p());
                    check!(updated_options.validate(), c"updated_options.Validate()");
                }
                if options.read_raw_js_snippet() {
                    rt::object!(string, t = read_raw_js_snippet(input_stream.cast()));
                    snippet_list.push_back(t);
                } else {
                    extract_snippets(snippet_list.p(), parser.p());
                }
                input_stream.close();
                if options.rebaseline() {
                    if !write_expectations_file(snippet_list.p(), platform.p(), updated_options.p(), input_filename) {
                        return 3;
                    }
                } else if options.check_baseline() {
                    check_failed |= check_baseline_expectations(
                        input_filename,
                        snippet_list.p(),
                        platform.p(),
                        updated_options.p(),
                    );
                }
                if options.baseline() {
                    snippet_list.clear_2();
                }
            }
        }
        if check_failed {
            return 4;
        }
    }
    if !options.baseline() {
        if {
            rt::object!(string, t = options.output_filename());
            rt::scoped!(path, t_2 = path::from_string(t));
            !write_expectations_file(snippet_list.p(), platform.p(), options, t_2.p())
        } {
            return 3;
        }
    }
    0
}
