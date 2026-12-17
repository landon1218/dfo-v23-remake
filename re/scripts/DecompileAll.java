// Decompile every function of the DFO client image into searchable text.
// Args: output-dir. Writes functions.tsv, strings.tsv and code_XXXX.c (one file per 64 KiB of code).
import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.data.StringDataInstance;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import ghidra.program.util.DefinedStringIterator;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;

public class DecompileAll extends GhidraScript {
    private PrintWriter open(File f) throws IOException {
        return new PrintWriter(new OutputStreamWriter(new BufferedOutputStream(new FileOutputStream(f)), StandardCharsets.UTF_8));
    }

    private static String clean(String s) {
        return s.replace("\\", "\\\\").replace("\t", "\\t").replace("\r", "\\r").replace("\n", "\\n");
    }

    @Override
    public void run() throws Exception {
        File dir = new File(getScriptArgs()[0]);
        dir.mkdirs();
        FunctionManager fm = currentProgram.getFunctionManager();

        try (PrintWriter out = open(new File(dir, "strings.tsv"))) {
            for (Data d : DefinedStringIterator.forProgram(currentProgram)) {
                String v = StringDataInstance.getStringDataInstance(d).getStringValue();
                if (v == null || v.length() < 3) continue;
                TreeSet<String> users = new TreeSet<>();
                for (Reference r : getReferencesTo(d.getAddress())) {
                    Function f = fm.getFunctionContaining(r.getFromAddress());
                    users.add(f != null ? f.getEntryPoint().toString() : "@" + r.getFromAddress());
                }
                out.println(d.getAddress() + "\t" + clean(v) + "\t" + String.join(",", users));
            }
        }

        DecompInterface dec = new DecompInterface();
        dec.setOptions(new DecompileOptions());
        dec.toggleCCode(true);
        dec.toggleSyntaxTree(false);
        dec.openProgram(currentProgram);
        int done = 0, failed = 0;
        long bucket = -1;
        PrintWriter code = null;
        try (PrintWriter idx = open(new File(dir, "functions.tsv"))) {
            for (Function f : fm.getFunctions(true)) {
                monitor.checkCancelled();
                long entry = f.getEntryPoint().getOffset();
                if ((entry >> 16) != bucket) {
                    if (code != null) code.close();
                    bucket = entry >> 16;
                    code = open(new File(dir, String.format("code_%04x.c", bucket)));
                }
                DecompileResults r = dec.decompileFunction(f, 60, monitor);
                boolean ok = r != null && r.decompileCompleted();
                code.println("// ===== " + f.getEntryPoint() + " " + f.getName() + " size=" + f.getBody().getNumAddresses());
                code.println(ok ? r.getDecompiledFunction().getC() : "// decompile failed: " + (r == null ? "null" : r.getErrorMessage()));
                idx.println(f.getEntryPoint() + "\t" + f.getName() + "\t" + f.getBody().getNumAddresses() + "\t"
                    + getReferencesTo(f.getEntryPoint()).length + "\t" + (ok ? "ok" : "fail"));
                if (ok) done++; else failed++;
                if ((done + failed) % 2000 == 0) println("progress " + (done + failed) + " of " + fm.getFunctionCount());
            }
        } finally {
            if (code != null) code.close();
        }
        println("decompiled " + done + ", failed " + failed);
    }
}
