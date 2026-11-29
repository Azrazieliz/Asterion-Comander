package com.asterion.control;

import java.nio.charset.StandardCharsets;

final class VerifiedCalculationStudy {
    public static void main(String[] args) throws java.io.IOException {
        String proposal = new String(System.in.readAllBytes(), StandardCharsets.UTF_8);
        AssistantCalculator.Receipt receipt = AssistantCalculator.evaluate(proposal);
        if (receipt == null || !receipt.ok()) {
            System.exit(2);
        }
        System.out.println(receipt.expression);
        System.out.println(receipt.value);
    }
}
