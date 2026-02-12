package com.pokerplanner.controllers;

import com.pokerplanner.models.Card;
import com.pokerplanner.services.DataStoreService;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequestMapping("/api/cards")
public class CardController {

    @Autowired
    private DataStoreService db;

    @GetMapping
    public List<Card> getCards() {
        return db.getCards();
    }
}
