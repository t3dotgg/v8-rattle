// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/generate-bytecode-expectations.cc

use crate::copies::lib::istream::istream;
use crate::imports::{cerr, cin, cout, strcmp, strncmp};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::{Platform, TracingController};
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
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
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::flags::save_flags::SaveFlags;
use crate::src::libplatform::default_platform::new_default_platform;
use crate::test_::unittests::interpreter::bytecode_expectations_parser::{
    BytecodeExpectationsHeaderOptions, BytecodeExpectationsParser, collect_golden_files,
};
use crate::test_::unittests::interpreter::bytecode_expectations_printer::BytecodeExpectationsPrinter;
use rt::offset_of;

pub static GOLDEN_FILES_PATH: rt::Global<*const i8> =
    rt::Global::new(c"test/unittests/interpreter/bytecode_expectations/".as_ptr());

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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            parsing_failed: (*other).parsing_failed,
            print_help: (*other).print_help,
            read_raw_js_snippet: (*other).read_raw_js_snippet,
            read_from_stdin: (*other).read_from_stdin,
            rebaseline: (*other).rebaseline,
            check_baseline: (*other).check_baseline,
            verbose: (*other).verbose,
            header_options: BytecodeExpectationsHeaderOptions::new_copy(&raw const (*other).header_options),
            input_filenames: vector::<path, allocator<path>>::new_copy_vector_2(&raw const (*other).input_filenames),
            output_filename: string::new_copy(&raw const (*other).output_filename),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).output_filename);
        vector::<path, allocator<path>>::destroy_2(&raw mut (*this).input_filenames);
        BytecodeExpectationsHeaderOptions::destroy(&raw mut (*this).header_options);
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
            input_filenames: vector::<path, allocator<path>>::new(),
            output_filename: string::new(),
        }
    }

    #[inline]
    pub unsafe fn print_help(this: *const Self) -> bool { (*this).print_help }

    #[inline]
    pub unsafe fn read_raw_js_snippet(this: *const Self) -> bool { (*this).read_raw_js_snippet }

    #[inline]
    pub unsafe fn read_from_stdin(this: *const Self) -> bool { (*this).read_from_stdin }

    #[inline]
    pub unsafe fn write_to_stdout(this: *const Self) -> bool {
        string::empty(&raw const (*this).output_filename) && !(*this).rebaseline
    }

    #[inline]
    pub unsafe fn rebaseline(this: *const Self) -> bool { (*this).rebaseline }

    #[inline]
    pub unsafe fn check_baseline(this: *const Self) -> bool { (*this).check_baseline }

    #[inline]
    pub unsafe fn baseline(this: *const Self) -> bool { (*this).rebaseline || (*this).check_baseline }

    #[inline]
    pub unsafe fn wrap(this: *const Self) -> bool { (*this).header_options.wrap }

    #[inline]
    pub unsafe fn module(this: *const Self) -> bool { (*this).header_options.module }

    #[inline]
    pub unsafe fn top_level(this: *const Self) -> bool { (*this).header_options.top_level }

    #[inline]
    pub unsafe fn verbose(this: *const Self) -> bool { (*this).verbose }

    #[inline]
    pub unsafe fn extra_flags(ret: *mut string, this: *const Self) {
        *ret = string::new_copy(&raw const (*this).header_options.extra_flags);
    }

    #[inline]
    pub unsafe fn suppress_runtime_errors(this: *const Self) -> bool { Self::baseline(this) && !(*this).verbose }

    #[inline]
    pub unsafe fn input_filenames(ret: *mut vector<path, allocator<path>>, this: *const Self) {
        *ret = vector::<path, allocator<path>>::new_copy_vector_2(&raw const (*this).input_filenames);
    }

    #[inline]
    pub unsafe fn output_filename(ret: *mut string, this: *const Self) {
        *ret = string::new_copy(&raw const (*this).output_filename);
    }

    #[inline]
    pub unsafe fn test_function_name(ret: *mut string, this: *const Self) {
        *ret = string::new_copy(&raw const (*this).header_options.test_function_name);
    }

    #[inline]
    pub unsafe fn header_options(this: *const Self) -> *const BytecodeExpectationsHeaderOptions {
        &raw const (*this).header_options
    }
}

impl rt::Destroy for ProgramOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProgramOptions) { ProgramOptions::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InitializationScope {
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
    pub allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub isolate: *mut Isolate,
}

impl V8InitializationScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }
}

impl rt::Destroy for V8InitializationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8InitializationScope) { V8InitializationScope::destroy(this) }
}

pub unsafe fn boolean_to_string(value: bool) -> *const i8 { if value { c"yes".as_ptr() } else { c"no".as_ptr() } }

impl ProgramOptions {
    pub unsafe fn from_command_line(ret: *mut Self, argc: i32, argv: *mut *mut i8) {
        *ret = Self::new();
        let _options = rt::guard(ret);
        for i in 1..argc {
            if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) != 0 {
                if strcmp(*argv.offset(i as isize), c"--raw-js".as_ptr()) == 0 {
                    (*ret).read_raw_js_snippet = true;
                } else if strcmp(*argv.offset(i as isize), c"--stdin".as_ptr()) == 0 {
                    (*ret).read_from_stdin = true;
                } else if strcmp(*argv.offset(i as isize), c"--rebaseline".as_ptr()) == 0 {
                    (*ret).rebaseline = true;
                } else if strcmp(*argv.offset(i as isize), c"--check-baseline".as_ptr()) == 0 {
                    (*ret).check_baseline = true;
                } else if strcmp(*argv.offset(i as isize), c"--no-wrap".as_ptr()) == 0 {
                    (*ret).header_options.wrap = false;
                } else if strcmp(*argv.offset(i as isize), c"--module".as_ptr()) == 0 {
                    (*ret).header_options.module = true;
                } else if strcmp(*argv.offset(i as isize), c"--top-level".as_ptr()) == 0 {
                    (*ret).header_options.top_level = true;
                } else if strcmp(*argv.offset(i as isize), c"--print-callee".as_ptr()) == 0 {
                    (*ret).header_options.print_callee = true;
                } else if strcmp(*argv.offset(i as isize), c"--verbose".as_ptr()) == 0 {
                    (*ret).verbose = true;
                } else if strncmp(*argv.offset(i as isize), c"--output=".as_ptr(), 9) == 0 {
                    string::assign_str_2(&raw mut (*ret).output_filename, (*argv.offset(i as isize)).add(9));
                } else if strncmp(*argv.offset(i as isize), c"--test-function-name=".as_ptr(), 21) == 0 {
                    string::assign_str_2(
                        &raw mut (*ret).header_options.test_function_name,
                        (*argv.offset(i as isize)).add(21),
                    );
                } else if strncmp(*argv.offset(i as isize), c"--".as_ptr(), 2) != 0 {
                    // It doesn't start with --
                    {
                        rt::temp!(t, path);
                        path::construct::<*mut i8, *mut i8>(t.p(), *argv.offset(i as isize));
                        vector::<path, allocator<path>>::push_back_move_6(&raw mut (*ret).input_filenames, t.live());
                    }
                } else {
                    fatal!(c"Unknown option: %s".as_ptr(), *argv.offset(i as isize));
                }
            }
        }
        if Self::rebaseline(ret) && Self::check_baseline(ret) {
            fatal!(c"Can't check baseline and rebaseline at the same time.");
        }
        if ((*ret).check_baseline || (*ret).rebaseline)
            && vector::<path, allocator<path>>::empty(&raw const (*ret).input_filenames)
        {
            if (*ret).verbose {
                print_i8(
                    print_str(print_str(cout.p(), c"Looking for golden files in ".as_ptr()), *GOLDEN_FILES_PATH.p()),
                    b'\n' as i8,
                );
            }
            {
                rt::temp!(t, vector<path, allocator<path>>);
                collect_golden_files(t.p(), *GOLDEN_FILES_PATH.p());
                vector::<path, allocator<path>>::assign_move_move(&raw mut (*ret).input_filenames, t.live());
            }
        }
        core::mem::forget(_options);
    }

    pub unsafe fn validate(this: *const Self) -> bool {
        if (*this).parsing_failed {
            return false;
        }
        if (*this).print_help {
            return true;
        }
        if !(*this).read_from_stdin && vector::<path, allocator<path>>::empty(&raw const (*this).input_filenames) {
            fatal!(c"No input file specified.");
        }
        if (*this).read_from_stdin && !vector::<path, allocator<path>>::empty(&raw const (*this).input_filenames) {
            fatal!(c"Reading from stdin, but input files supplied.");
        }
        if Self::baseline(this) && (*this).read_raw_js_snippet {
            fatal!(c"Cannot use --rebaseline or --check-baseline on a raw JS snippet.");
        }
        if Self::baseline(this) && !string::empty(&raw const (*this).output_filename) {
            fatal!(c"Output file cannot be specified together with --rebaseline or --check-baseline.");
        }
        if Self::baseline(this) && (*this).read_from_stdin {
            fatal!(c"Cannot --rebaseline or --check-baseline when input is --stdin.");
        }
        if vector::<path, allocator<path>>::size(&raw const (*this).input_filenames) > 1
            && !Self::baseline(this)
            && !Self::read_raw_js_snippet(this)
        {
            fatal!(c"Multiple input files, but no --rebaseline, --check-baseline or --raw-js specified.");
        }
        if {
            rt::temp!(t, string);
            Self::top_level(this)
                && !string::empty({
                    Self::test_function_name(t.p(), this);
                    t.live()
                })
        } {
            fatal!(c"Test function name specified while processing top level code.");
        }
        if Self::module(this) && (!Self::top_level(this) || Self::wrap(this)) {
            fatal!(c"The flag --module currently requires --top-level and --no-wrap.");
        }
        true
    }

    pub unsafe fn update_from_header(this: *mut Self, parser: *mut BytecodeExpectationsParser) {
        {
            rt::temp!(t, BytecodeExpectationsHeaderOptions);
            BytecodeExpectationsParser::parse_header(t.p(), parser);
            BytecodeExpectationsHeaderOptions::assign_move(&raw mut (*this).header_options, t.live());
        }
    }

    pub unsafe fn print_header(this: *const Self, stream: *mut ostream) {
        print_str(
            print_str(print_str(stream, c"---".as_ptr()), c"\nwrap: ".as_ptr()),
            boolean_to_string((*this).header_options.wrap),
        );
        if !string::empty(&raw const (*this).header_options.test_function_name) {
            print_string(
                print_str(stream, c"\ntest function name: ".as_ptr()),
                &raw const (*this).header_options.test_function_name,
            );
        }
        if (*this).header_options.module {
            print_str(stream, c"\nmodule: yes".as_ptr());
        }
        if (*this).header_options.top_level {
            print_str(stream, c"\ntop level: yes".as_ptr());
        }
        if (*this).header_options.print_callee {
            print_str(stream, c"\nprint callee: yes".as_ptr());
        }
        if !string::empty(&raw const (*this).header_options.extra_flags) {
            print_string(print_str(stream, c"\nextra flags: ".as_ptr()), &raw const (*this).header_options.extra_flags);
        }
        print_str(stream, c"\n\n".as_ptr());
    }
}

impl V8InitializationScope {
    pub unsafe fn new(exec_path: *const i8) -> Self {
        let mut this = Self {
            platform: new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ),
            allocator: unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::new(),
            isolate: std::ptr::null_mut::<Isolate>(),
        };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).enable_lazy_source_positions, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).function_context_cells, false);
        // The bytecode expectations printer changes flags; this is not security
        // relevant, allow this.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        check!(
            V8::initialize_icu_default_location(exec_path, std::ptr::null::<i8>()),
            c"v8::V8::InitializeICUDefaultLocation(exec_path)"
        );
        V8::initialize_external_startup_data(exec_path);
        V8::initialize_platform(this.platform.get());
        V8::initialize();
        rt::object!(create_params = CreateParams::construct());
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::reset_ptr::<(), (), ()>(
            &raw mut this.allocator,
            ArrayBufferAllocator::new_default_allocator(),
        );
        (*create_params).array_buffer_allocator = this.allocator.get();
        this.isolate = Isolate::make(create_params);
        this
    }

    pub unsafe fn destroy(this: *mut Self) {
        Isolate::dispose((*this).isolate);
        V8::dispose();
        V8::dispose_platform();
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).allocator,
        );
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
    }
}

pub unsafe fn read_raw_js_snippet(ret: *mut string, stream: *mut istream) {
    rt::object!(body_buffer = stringstream::construct());
    rt::check!(
        !ios::not(rt::virtual_base_const::<ostream, ios>(
            ostream::shl_streambuf(
                (body_buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                ios::rdbuf(rt::virtual_base::<istream, ios>(stream, -3))
            ),
            -3
        )),
        v8_fatal,
        c"body_buffer << stream->rdbuf()"
    );
    stringstream::str(ret, body_buffer);
}

pub unsafe fn extract_snippets(
    snippet_list: *mut vector<string, allocator<string>>,
    parser: *mut BytecodeExpectationsParser,
) {
    rt::scoped!(string, snippet = string::new());
    let mut line: i32 = 0;
    while BytecodeExpectationsParser::read_next_snippet(parser, &raw mut snippet, &raw mut line) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(snippet_list, &raw const snippet);
    }
}

pub unsafe fn generate_expectations_file(
    stream: *mut ostream,
    snippet_list: *const vector<string, allocator<string>>,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) {
    rt::object!(save_flags = SaveFlags::construct());
    let _isolate_scope = rt::scoped(IsolateScope::new(V8InitializationScope::isolate(platform)));
    let _handle_scope = rt::scoped(HandleScope::new(V8InitializationScope::isolate(platform)));
    let context = Context::make(
        V8InitializationScope::isolate(platform),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    if {
        rt::temp!(t, string);
        ProgramOptions::extra_flags(t.p(), options);
        !string::empty(t.live())
    } {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            ProgramOptions::extra_flags(t.p(), options);
            V8::set_flags_from_string_with_length(
                string::c_str(t.live()),
                string::length({
                    ProgramOptions::extra_flags(t_2.p(), options);
                    t_2.live()
                }),
            );
        }
    }
    rt::scoped!(
        BytecodeExpectationsPrinter,
        printer = BytecodeExpectationsPrinter::new(V8InitializationScope::isolate(platform))
    );
    BytecodeExpectationsPrinter::set_options(&raw mut printer, ProgramOptions::header_options(options));
    print_str(stream, c"#\n# Autogenerated by generate-bytecode-expectations.\n#\n\n".as_ptr());
    ProgramOptions::print_header(options, stream);
    for snippet in rt::each(
        vector::<string, allocator<string>>::begin(snippet_list).__i,
        vector::<string, allocator<string>>::end(snippet_list).__i,
    ) {
        ostream::shl(print_str(stream, c"---".as_ptr()), Some(endl));
        BytecodeExpectationsPrinter::print_expectation(&raw const printer, stream, snippet);
    }
}

pub unsafe fn write_expectations_file(
    snippet_list: *const vector<string, allocator<string>>,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
    output_filename: *const path,
) -> bool {
    rt::object!(output_file_handle = ofstream::construct());
    if !ProgramOptions::write_to_stdout(options) {
        ofstream::open(output_file_handle, output_filename, ios_base::BINARY);
        if !ofstream::is_open(output_file_handle) {
            fatal!(c"Could not open %s for writing.".as_ptr(), path::c_str(output_filename));
        }
    }
    let output_stream: *mut ostream =
        if ProgramOptions::write_to_stdout(options) { cout.p() } else { output_file_handle as *mut ostream };
    generate_expectations_file(output_stream, snippet_list, platform, options);
    true
}

pub unsafe fn write_expectations_to_string(
    ret: *mut string,
    snippet_list: *const vector<string, allocator<string>>,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) {
    rt::object!(output_string = stringstream::construct());
    generate_expectations_file(
        (output_string as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        snippet_list,
        platform,
        options,
    );
    stringstream::str(ret, output_string);
}

pub unsafe fn print_message(message: Local<Message>, p2: Local<Value>) {
    {
        rt::temp!(t, Utf8Value);
        print_i8(
            print_str(
                print_str(cerr.p(), c"INFO: ".as_ptr()),
                Utf8Value::deref_mut({
                    Utf8Value::construct(
                        t.p(),
                        Isolate::get_current(),
                        Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&raw const message))),
                    );
                    t.live()
                }),
            ),
            b'\n' as i8,
        );
    }
}

pub unsafe fn print_message_plain(p0: usize, p1: usize) { print_message(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn discard_message_plain(p0: usize, p1: usize) { discard_message(rt::same_bytes(p0), rt::same_bytes(p1)) }

pub unsafe fn discard_message(p1: Local<Message>, p2: Local<Value>) {}

pub unsafe fn print_usage(exec_path: *const i8) {
    print_str(print_str(print_str(cerr.p(), c"\nUsage: ".as_ptr()), exec_path), c" [OPTIONS]... [INPUT FILES]...\n\nOptions:\n  --help        Print this help message.\n  --verbose     Emit messages about the progress of the tool.\n  --raw-js      Read raw JavaScript, instead of the output format.\n  --stdin       Read from standard input instead of file.\n  --rebaseline  Rebaseline input snippet file.\n  --check-baseline   Checks the current baseline is valid.\n  --no-wrap     Do not wrap the snippet in a function.\n  --print-callee     Print bytecode of callee, function should return arguments.callee.\n  --module      Compile as JavaScript module.\n  --test-function-name=foo  Specify the name of the test function.\n  --top-level   Process top level code, not the top-level function.\n  --output=file.name\n      Specify the output file. If not specified, output goes to stdout.\n  --pool-type=(number|string|mixed)\n      Specify the type of the entries in the constant pool (default: mixed).\n\nWhen using --rebaseline or --check-baseline, flags --no-wrap,\n--test-function-name and --pool-type will be overridden by the\noptions specified in the input file header.\n\nEach raw JavaScript file is interpreted as a single snippet.\n\nThis tool is intended as a help in writing tests.\nPlease, DO NOT blindly copy and paste the output into the test suite.\n".as_ptr());
}

pub unsafe fn check_baseline_expectations(
    input_filename: *const path,
    snippet_list: *const vector<string, allocator<string>>,
    platform: *const V8InitializationScope,
    options: *const ProgramOptions,
) -> bool {
    rt::object!(string, actual = write_expectations_to_string(snippet_list, platform, options));
    rt::object!(input_stream = ifstream::construct(input_filename, ios_base::IN));
    if !ifstream::is_open(input_stream) {
        fatal!(c"Could not open %s for reading.".as_ptr(), path::c_str(input_filename));
    }
    let mut check_failed = false;
    rt::scoped!(
        string,
        expected = string::with_first_i8_2(
            istreambuf_iterator::from_istream(input_stream as *mut istream),
            istreambuf_iterator::new(),
            rt::zeroed!(allocator<i8>)
        )
    );
    if !eq(&raw const expected, actual) {
        print_path(print_str(cerr.p(), c"Mismatch: ".as_ptr()), input_filename);
        check_failed = true;
        if string::size(&raw const expected) != string::size(actual) {
            print_str(
                ostream::shl_usize(
                    print_str(
                        ostream::shl_usize(
                            print_str(cerr.p(), c"  Expected size (".as_ptr()),
                            string::size(&raw const expected),
                        ),
                        c") != actual size (".as_ptr(),
                    ),
                    string::size(actual),
                ),
                c")".as_ptr(),
            );
        }
        let mut line: i32 = 1;
        let mut i: usize = 0;
        while i < string::size(&raw const expected).min(string::size(actual)) {
            if *string::index_mut(&raw mut expected, i) != *string::index_mut(actual, i) {
                // Find the start of the line that has the mismatch carefully
                // handling the case where it's the first line that mismatches.
                let mut start: usize = if *string::index_mut(&raw mut expected, i) as u8 != b'\n' {
                    string::rfind_str(&raw const expected, c"\n".as_ptr(), i)
                } else {
                    string::rfind_str(actual, c"\n".as_ptr(), i)
                };
                if start == usize::MAX {
                    start = 0;
                } else {
                    start += 1;
                }
                // If there is no new line, then these two lines will consume the
                // remaining characters in the string, because npos - start will
                // always be longer than the string itself.
                let mut expected_line = rt::room!(string);
                string::substr(
                    &raw mut expected_line,
                    &raw const expected,
                    start,
                    string::find_str(&raw const expected, c"\n".as_ptr(), i).wrapping_sub(start),
                );
                let _expected_line = rt::guard(&raw mut expected_line);
                let mut actual_line = rt::room!(string);
                string::substr(
                    &raw mut actual_line,
                    actual,
                    start,
                    string::find_str(actual, c"\n".as_ptr(), i).wrapping_sub(start),
                );
                let _actual_line = rt::guard(&raw mut actual_line);
                print_str(
                    ostream::shl_i32(print_str(cerr.p(), c"  First mismatch on line ".as_ptr()), line),
                    c")".as_ptr(),
                );
                print_str(
                    print_string(print_str(cerr.p(), c"    Expected : '".as_ptr()), &raw const expected_line),
                    c"'".as_ptr(),
                );
                print_str(
                    print_string(print_str(cerr.p(), c"    Actual   : '".as_ptr()), &raw const actual_line),
                    c"'".as_ptr(),
                );
                break;
            }
            if *string::index_mut(&raw mut expected, i) as u8 == b'\n' {
                line = line.wrapping_add(1);
            }
            i += 1;
        }
    }
    check_failed
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    rt::object!(options = ProgramOptions::from_command_line(argc, argv));
    if !ProgramOptions::validate(options) || ProgramOptions::print_help(options) {
        print_usage(*argv.add(0));
        return if ProgramOptions::print_help(options) { 0 } else { 1 };
    }
    rt::scoped!(V8InitializationScope, platform = V8InitializationScope::new(*argv.add(0)));
    {
        let _isolate_scope = rt::scoped(IsolateScope::new(V8InitializationScope::isolate(&raw const platform)));
        Isolate::add_message_listener(
            V8InitializationScope::isolate(&raw const platform),
            if ProgramOptions::suppress_runtime_errors(options) {
                Some(discard_message_plain)
            } else {
                Some(print_message_plain)
            },
            Local::<Value>::new(),
        );
    }
    rt::scoped!(vector<string, allocator<string>>, snippet_list = vector::<string, allocator<string>>::new());
    if ProgramOptions::read_from_stdin(options) {
        // Rebaseline will never get here, so we will always take the
        // generate_expectations_file at the end of this function.
        if ProgramOptions::read_raw_js_snippet(options) {
            {
                rt::temp!(t, string);
                read_raw_js_snippet(t.p(), cin.p());
                vector::<string, allocator<string>>::push_back(&raw mut snippet_list, t.live());
            }
        } else {
            let mut parser = BytecodeExpectationsParser::new(cin.p());
            extract_snippets(&raw mut snippet_list, &raw mut parser);
        }
    } else {
        let mut check_failed = false;
        {
            let mut range = rt::room!(vector<path, allocator<path>>);
            ProgramOptions::input_filenames(&raw mut range, options);
            let _range = rt::guard(&raw mut range);
            for input_filename in rt::each(
                vector::<path, allocator<path>>::begin_mut(&raw mut range).__i,
                vector::<path, allocator<path>>::end_mut(&raw mut range).__i,
            ) {
                if ProgramOptions::verbose(options) {
                    print_i8(print_path(print_str(cerr.p(), c"Processing ".as_ptr()), input_filename), b'\n' as i8);
                }
                rt::object!(input_stream = ifstream::construct(input_filename, ios_base::IN));
                if !ifstream::is_open(input_stream) {
                    fatal!(c"Could not open %s for reading.".as_ptr(), path::c_str(input_filename));
                }
                let mut parser = BytecodeExpectationsParser::new(input_stream as *mut istream);
                rt::scoped!(ProgramOptions, updated_options = ProgramOptions::new_copy(options));
                if ProgramOptions::baseline(options) {
                    ProgramOptions::update_from_header(&raw mut updated_options, &raw mut parser);
                    check!(ProgramOptions::validate(&raw const updated_options), c"updated_options.Validate()");
                }
                if ProgramOptions::read_raw_js_snippet(options) {
                    {
                        rt::temp!(t, string);
                        read_raw_js_snippet(t.p(), input_stream as *mut istream);
                        vector::<string, allocator<string>>::push_back(&raw mut snippet_list, t.live());
                    }
                } else {
                    extract_snippets(&raw mut snippet_list, &raw mut parser);
                }
                ifstream::close(input_stream);
                if ProgramOptions::rebaseline(options) {
                    if !write_expectations_file(
                        &raw const snippet_list,
                        &raw const platform,
                        &raw const updated_options,
                        input_filename,
                    ) {
                        return 3;
                    }
                } else if ProgramOptions::check_baseline(options) {
                    check_failed |= check_baseline_expectations(
                        input_filename,
                        &raw const snippet_list,
                        &raw const platform,
                        &raw const updated_options,
                    );
                }
                if ProgramOptions::baseline(options) {
                    vector::<string, allocator<string>>::clear_2(&raw mut snippet_list);
                }
            }
        }
        if check_failed {
            return 4;
        }
    }
    if !ProgramOptions::baseline(options) {
        if {
            rt::temp!(t, string);
            rt::temp!(t_2, path);
            ProgramOptions::output_filename(t.p(), options);
            *t_2.p() = path::from_string(t.live());
            !write_expectations_file(&raw const snippet_list, &raw const platform, options, t_2.live())
        } {
            return 3;
        }
    }
    0
}
