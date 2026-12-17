// Decompile the functions that took too long in DecompileAll. Args: out-dir, seconds each, then addresses.
// Each goes into out-dir/big_ADDRESS.c.
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.listing.*;
import java.io.*;
import java.nio.charset.StandardCharsets;

public class DecompileSome extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        for (int i = 2; i < args.length; i++) {
            DecompInterface dec = new DecompInterface();
            DecompileOptions options = new DecompileOptions();
            options.setMaxPayloadMBytes(512);
            options.setMaxInstructions(1000000);
            dec.setOptions(options);
            dec.openProgram(currentProgram);
            Function f = getFunctionAt(toAddr(args[i]));
            DecompileResults r = dec.decompileFunction(f, Integer.parseInt(args[1]), monitor);
            String text = r.getDecompiledFunction() != null ? r.getDecompiledFunction().getC() : "// failed: " + r.getErrorMessage();
            try (PrintWriter out = new PrintWriter(new File(args[0], "big_" + args[i] + ".c"), StandardCharsets.UTF_8)) {
                out.print(text);
            }
            println(args[i] + " " + text.length());
            dec.dispose();
        }
    }
}
