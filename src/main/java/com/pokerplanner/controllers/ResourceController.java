package com.pokerplanner.controllers;

import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;

import java.util.UUID;

@Controller
public class ResourceController {

    @GetMapping("/")
    public String index() {
        return "index";
    }

    @GetMapping("/room/{id}")
    public String room(@PathVariable UUID id) {
        return "room";
    }
}
