package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import org.json.JSONObject;
public final class ControlSkillReceiptBridge {
    public static void main(String[] args) throws Exception {
        if (args.length == 0) throw new IllegalArgumentException("fixture required");
        for (String file : args) {
            JSONObject v = new JSONObject(Files.readString(Path.of(file), StandardCharsets.UTF_8));
            boolean accepted = true;
            try {
                ControlSkillReceipt.validate(v.getJSONObject("run"), v.getJSONArray("steps"),
                    v.getString("skillId"), v.getString("revision"), v.getInt("version"), v.getString("requestId"));
            } catch (Exception failure) { accepted = false; }
            if (accepted != v.getBoolean("valid")) throw new AssertionError(file + ": accepted=" + accepted);
            System.out.println(file + ": " + (accepted ? "accepted" : "rejected"));
        }
    }
}