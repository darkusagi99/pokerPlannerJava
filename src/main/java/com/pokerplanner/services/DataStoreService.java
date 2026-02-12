package com.pokerplanner.services;

import com.pokerplanner.models.Card;
import com.pokerplanner.models.Room;
import com.pokerplanner.models.User;
import org.springframework.stereotype.Service;

import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.CopyOnWriteArrayList;

@Service
public class DataStoreService {
    private final List<User> userStore = new CopyOnWriteArrayList<>();
    private final List<Room> roomStore = new CopyOnWriteArrayList<>();
    private final List<Card> cards = new CopyOnWriteArrayList<>(initCards());

    private List<Card> initCards() {
        List<Card> cardList = new ArrayList<>();
        Object[][] data = {
                {0.0f, "0"}, {0.5f, "0,5"}, {1.0f, "1"}, {2.0f, "2"},
                {3.0f, "3"}, {5.0f, "5"}, {8.0f, "8"}, {13.0f, "13"},
                {20.0f, "20"}, {40.0f, "40"}, {100.0f, "100"},
                {-1.0f, "?"}, {-2.0f, "∞"}, {-3.0f, "☕"}
        };
        for (Object[] d : data) {
            cardList.add(new Card(UUID.randomUUID(), (Float) d[0], (String) d[1]));
        }
        return cardList;
    }

    public List<User> getUserStore() { return userStore; }
    public List<Room> getRoomStore() { return roomStore; }
    public List<Card> getCards() { return cards; }
}
