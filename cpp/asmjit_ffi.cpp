#include "asmjit/x86.h"
#include "asmjit/a64.h"
#include "asmjit_ffi.hpp"
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <string>

/// JIT compiler interface (internal C++ class)
class JitCompiler {
public:
    virtual ~JitCompiler() = default;
    virtual double run(const double x, const double y) const = 0;
};

/// X86/X64 AsmJit based JitCompiler
class X86Compiler : public JitCompiler {
public:
    using CompiledFunction = double (*)(const double x, const double y);
    CompiledFunction compiledFunction;

    double run(const double x, const double y) const override {
        return compiledFunction(x, y);
    }

    static std::unique_ptr<JitCompiler> compile(const CProgram* program) {
        asmjit::CodeHolder code;
        code.init(runtime().environment(), runtime().cpuFeatures());

        asmjit::StringLogger logger;
        logger.setFlags(asmjit::FormatFlags::kMachineCode);
        code.setLogger(&logger);

        asmjit::x86::Compiler c(&code);

        X86CodeEmitter emitter(c);
        emitter.emit(program);

        asmjit::Error err = c.finalize();
        if (err != asmjit::kErrorOk) {
            throw std::runtime_error("AsmJit compilation failed");
        }

        CompiledFunction compiledFunction;
        runtime().add(&compiledFunction, &code);

        auto compiler = std::make_unique<X86Compiler>();
        compiler->compiledFunction = compiledFunction;
        return compiler;
    }

private:
    // Runtime for X86 code.
    static asmjit::JitRuntime& runtime() {
        static asmjit::JitRuntime instance;
        return instance;
    }

    // Emitter for X86 code.
    struct X86CodeEmitter {
        asmjit::x86::Compiler& c;
        bool has_avx;

        // A register holds either 64-bit integer or 64-bit floating point value.
        struct Register {
            uint32_t idx;
            asmjit::x86::Vec xmm;
            Register(uint32_t idx) : idx(idx), xmm() {}
        };

        std::map<uint32_t, Register> registers;

        X86CodeEmitter(asmjit::x86::Compiler& c): c(c) {
            has_avx = runtime().cpuFeatures().x86().hasAVX();
        }

        Register& get_register(uint32_t regId) {
            auto it = registers.find(regId);
            if (it != registers.end())
                return it->second;
            auto [it2, inserted] = registers.emplace(regId, Register(regId));
            return it2->second;
        }

        asmjit::x86::Mem const_(double value) {
            return c.newDoubleConst(asmjit::ConstPoolScope::kGlobal, value);
        }

        template<typename X, typename Y>
        void movsd(const X& x, const Y& y) {
            has_avx ? c.vmovsd(x, y) : c.movsd(x, y);
        }

        void movsd(const asmjit::x86::Vec& x, const asmjit::x86::Vec& y) {
            has_avx ? c.vmovsd(x, x, y) : c.movsd(x, y);
        }

        void emit(const CProgram* program) {
            if (!program || program->count == 0) {
                throw std::runtime_error("Empty program");
            }

            auto comment = [this](const std::string& text) {
                std::string full_comment = "### " + text;
                c.comment(full_comment.c_str());
            };

            auto func = c.addFunc(asmjit::FuncSignature::build<double, double, double>(asmjit::CallConvId::kCDecl));
            auto x_param = c.newXmm("x");
            auto y_param = c.newXmm("y");
            func->setArg(0, x_param);
            func->setArg(1, y_param);


            for (size_t i = 0; i < program->count; i++) {
                const auto& op = program->operations[i];
                emit_operation(op, x_param, y_param, comment);
            }

            // Returns result of the last instruction
            auto last_id = program->operations[program->count - 1].id;
            Register& result_reg = get_register(last_id);
            c.ret(result_reg.xmm);
            c.endFunc();
        }

        void emit_operation(const COperation& op,
                          const asmjit::x86::Vec& x_param,
                          const asmjit::x86::Vec& y_param,
                          std::function<void(const std::string&)> comment) {

            Register& result_reg = get_register(op.id);
            result_reg.xmm = c.newXmm();

            switch (op.kind) {
                case OP_CONSTANT: {
                    double value = op.data.constant_value;
                    comment("const (id=" + std::to_string(op.id) + ", value=" + std::to_string(value) + ")");
                    movsd(result_reg.xmm, const_(value));
                    break;
                }
                case OP_VARIABLE_X: {
                    comment("var-x (id=" + std::to_string(op.id) + ")");
                    movsd(result_reg.xmm, x_param);
                    break;
                }
                case OP_VARIABLE_Y: {
                    comment("var-y (id=" + std::to_string(op.id) + ")");
                    movsd(result_reg.xmm, y_param);
                    break;
                }
                case OP_ADD: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("add (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    movsd(result_reg.xmm, left_reg.xmm);
                    has_avx ? c.vaddsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                            : c.addsd(result_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_SUB: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("sub (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    movsd(result_reg.xmm, left_reg.xmm);
                    has_avx ? c.vsubsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                            : c.subsd(result_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MUL: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("mul (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    movsd(result_reg.xmm, left_reg.xmm);
                    has_avx ? c.vmulsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                            : c.mulsd(result_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MIN: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("min (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    movsd(result_reg.xmm, left_reg.xmm);
                    has_avx ? c.vminsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                            : c.minsd(result_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MAX: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("max (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    movsd(result_reg.xmm, left_reg.xmm);
                    has_avx ? c.vmaxsd(result_reg.xmm, result_reg.xmm, right_reg.xmm)
                            : c.maxsd(result_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_NEG: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("neg (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    auto neg_zero = c.newDoubleConst(asmjit::ConstPoolScope::kGlobal, -0.0);
                    movsd(result_reg.xmm, neg_zero);
                    has_avx ? c.vxorpd(result_reg.xmm, result_reg.xmm, operand_reg.xmm)
                            : c.xorpd(result_reg.xmm, operand_reg.xmm);
                    break;
                }
                case OP_SQUARE: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("square (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    movsd(result_reg.xmm, operand_reg.xmm);
                    has_avx ? c.vmulsd(result_reg.xmm, result_reg.xmm, operand_reg.xmm)
                            : c.mulsd(result_reg.xmm, operand_reg.xmm);
                    break;
                }
                case OP_SQRT: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("sqrt (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    has_avx ? c.vsqrtsd(result_reg.xmm, operand_reg.xmm, operand_reg.xmm)
                            : c.sqrtsd(result_reg.xmm, operand_reg.xmm);
                    break;
                }
                default:
                    throw std::runtime_error("Unsupported operation: " + std::to_string(op.kind));
            }
        }
    };

};

/// ARM AsmJit based JitCompiler
class ArmCompiler : public JitCompiler {
public:
    using CompiledFunction = double (*)(const double x, const double y);
    CompiledFunction compiledFunction = nullptr;

    double run(const double x, const double y) const override {
        return compiledFunction(x, y);
    }

    static std::unique_ptr<JitCompiler> compile(const CProgram* program) {
        asmjit::CodeHolder code;
        code.init(runtime().environment(), runtime().cpuFeatures());

        asmjit::StringLogger logger;
        logger.setFlags(asmjit::FormatFlags::kMachineCode);
        code.setLogger(&logger);

        asmjit::a64::Compiler c(&code);

        ArmCodeEmitter emitter(c);
        emitter.emit(program);

        asmjit::Error err = c.finalize();
        if (err != asmjit::kErrorOk) {
            throw std::runtime_error("AsmJit compilation failed");
        }

        CompiledFunction compiledFunction;
        runtime().add(&compiledFunction, &code);

        auto compiler = std::make_unique<ArmCompiler>();
        compiler->compiledFunction = compiledFunction;
        return compiler;
    }

private:
    // Runtime for Aarch64 code.
    static asmjit::JitRuntime& runtime() {
        static asmjit::JitRuntime instance;
        return instance;
    }

    // Emitter for Aarch64 code.
    struct ArmCodeEmitter {
        asmjit::a64::Compiler& c;

        // A register holds either 64-bit integer or 64-bit floating point value.
        struct Register {
            uint32_t idx;
            asmjit::a64::Vec xmm;
            Register(uint32_t idx) : idx(idx), xmm() {}
        };

        std::map<uint32_t, Register> registers;

        ArmCodeEmitter(asmjit::a64::Compiler& c): c(c) {
        }

        Register& get_register(uint32_t regId) {
            auto it = registers.find(regId);
            if (it != registers.end())
                return it->second;
            auto [it2, inserted] = registers.emplace(regId, Register(regId));
            return it2->second;
        }

        asmjit::a64::Mem const_(double value) {
            return c.newDoubleConst(asmjit::ConstPoolScope::kGlobal, value);
        }

        void emit(const CProgram* program) {
            if (!program || program->count == 0) {
                throw std::runtime_error("Empty program");
            }

            auto comment = [this](const std::string& text) {
                std::string full_comment = "### " + text;
                c.comment(full_comment.c_str());
            };

            auto func = c.addFunc(asmjit::FuncSignature::build<double, double, double>(asmjit::CallConvId::kCDecl));
            auto x_param = c.newVecD("x");
            auto y_param = c.newVecD("y");
            func->setArg(0, x_param);
            func->setArg(1, y_param);


            for (size_t i = 0; i < program->count; i++) {
                const auto& op = program->operations[i];
                emit_operation(op, x_param, y_param, comment);
            }

            // Returns result of the last instruction
            auto last_id = program->operations[program->count - 1].id;
            Register& result_reg = get_register(last_id);
            c.ret(result_reg.xmm);
            c.endFunc();
        }

        void emit_operation(const COperation& op,
                          const asmjit::a64::Vec& x_param,
                          const asmjit::a64::Vec& y_param,
                          std::function<void(const std::string&)> comment) {

            Register& result_reg = get_register(op.id);
            result_reg.xmm = c.newVecD();

            switch (op.kind) {
                case OP_CONSTANT: {
                    double value = op.data.constant_value;
                    comment("const (id=" + std::to_string(op.id) + ", value=" + std::to_string(value) + ")");
                    c.ldr(result_reg.xmm, const_(value));
                    break;
                }
                case OP_VARIABLE_X: {
                    comment("var-x (id=" + std::to_string(op.id) + ")");
                    c.fmov(result_reg.xmm, x_param);
                    break;
                }
                case OP_VARIABLE_Y: {
                    comment("var-y (id=" + std::to_string(op.id) + ")");
                    c.fmov(result_reg.xmm, y_param);
                    break;
                }
                case OP_ADD: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("add (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    c.fadd(result_reg.xmm, left_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_SUB: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("sub (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    c.fsub(result_reg.xmm, left_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MUL: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("mul (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    c.fmul(result_reg.xmm, left_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MIN: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("min (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    c.fmin(result_reg.xmm, left_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_MAX: {
                    Register& left_reg = get_register(op.data.binary.left);
                    Register& right_reg = get_register(op.data.binary.right);
                    comment("max (id=" + std::to_string(op.id) + ", left=" + std::to_string(op.data.binary.left) +
                           ", right=" + std::to_string(op.data.binary.right) + ")");
                    c.fmax(result_reg.xmm, left_reg.xmm, right_reg.xmm);
                    break;
                }
                case OP_NEG: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("neg (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    c.fneg(result_reg.xmm, operand_reg.xmm);
                    break;
                }
                case OP_SQUARE: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("square (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    c.fmul(result_reg.xmm, operand_reg.xmm, operand_reg.xmm);
                    break;
                }
                case OP_SQRT: {
                    Register& operand_reg = get_register(op.data.unary.operand);
                    comment("sqrt (id=" + std::to_string(op.id) + ", operand=" + std::to_string(op.data.unary.operand) + ")");
                    c.fsqrt(result_reg.xmm, operand_reg.xmm);
                    break;
                }
                default:
                    throw std::runtime_error("Unsupported operation: " + std::to_string(op.kind));
            }
        }
    };
};

// C FFI Implementation
extern "C" {

CJitCompiler* create_compiler(const CProgram* program) {
    if (!program || !program->operations || program->count == 0) {
        return nullptr;
    }

    try {
        std::unique_ptr<JitCompiler> compiler;

#if defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)
        compiler = X86Compiler::compile(program);
#elif defined(__aarch64__) || defined(_M_ARM64)
        compiler = ArmCompiler::compile(program);
#else
        return nullptr; // Unsupported architecture
#endif

        return reinterpret_cast<CJitCompiler*>(compiler.release());
    }
    catch (const std::exception& e) {
        std::cerr << "Compiler creation failed: " << e.what() << std::endl;
        return nullptr;
    }
}

double evaluate_compiler(const CJitCompiler* compiler, double x, double y) {
    if (!compiler) {
        return 0.0;
    }

    try {
        const auto* cpp_compiler = reinterpret_cast<const JitCompiler*>(compiler);
        return cpp_compiler->run(x, y);
    }
    catch (const std::exception& e) {
        std::cerr << "Evaluation failed: " << e.what() << std::endl;
        return 0.0;
    }
}

void destroy_compiler(CJitCompiler* compiler) {
    if (compiler) {
        auto* cpp_compiler = reinterpret_cast<JitCompiler*>(compiler);
        delete cpp_compiler;
    }
}

} // extern "C"
