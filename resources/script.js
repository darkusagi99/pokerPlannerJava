(async function () {
    const input = document.getElementById('roomName');
    const createRoomBtn = document.getElementById('createRoomBtn');
    const msg = document.getElementById('messageSpan');
    const list = document.getElementById('roomList');
    const userBar = document.getElementById('userBar');

    const cardsGrid = document.getElementById('cardsGrid');
    const votesList = document.getElementById('votesList');
    const clearVotesBtn = document.getElementById('clearVotesBtn');
    const toggleValuesBtn = document.getElementById('toggleValuesBtn');
    const wsStatusEl = document.getElementById('wsStatus');

    const LS_KEY = 'username';

    function getUser() {
        try {
            return JSON.parse(localStorage.getItem(LS_KEY) || 'null');
        } catch (_) {
            return null;
        }
    }

    function setUser(u) {
        localStorage.setItem(LS_KEY, JSON.stringify(u));
    }

    function clearUser() {
        localStorage.removeItem(LS_KEY);
    }

    function renderUserBar() {
        const u = getUser();
        userBar.innerHTML = '';
        if (!u) {
            const label = document.createElement('label');
            label.htmlFor = 'loginName';
            label.textContent = 'Name:';
            const nameInput = document.createElement('input');
            nameInput.id = 'loginName';
            nameInput.placeholder = 'Enter your name';
            const loginBtn = document.createElement('button');
            loginBtn.type = 'button';
            loginBtn.textContent = 'Connect';
            loginBtn.addEventListener('click', () => doLogin(nameInput, msg));
            nameInput.addEventListener('keydown', (e) => {
                if (e.key === 'Enter') doLogin(nameInput, msg);
            });
            userBar.appendChild(label);
            userBar.appendChild(nameInput);
            userBar.appendChild(loginBtn);
        } else {
            const span = document.createElement('span');
            span.textContent = `${u.name}`;
            const changeBtn = document.createElement('button');
            changeBtn.type = 'button';
            changeBtn.textContent = 'Disconnect';
            changeBtn.addEventListener('click', async () => {
                await disconnectUser();
                renderUserBar();
            });
            userBar.appendChild(span);
            userBar.appendChild(changeBtn);
        }
    }

    async function checkLogin() {

        let user = JSON.parse(localStorage.getItem(LS_KEY) || 'null');

        const res = await fetch(`/api/users/${encodeURIComponent(user.id)}`);

        const text = await res.text();
        let data = null;
        try {
            data = text ? JSON.parse(text) : null;
        } catch (_) {
        }

        if (res.status === 200 && data && data.id) {
            if(user.name !== data.name) {
                connectUser(user.name);
            }
        } else {
            connectUser(user.name);
        }
    }

    async function doLogin(nameInput) {
        const name = (nameInput.value || '').trim();
        clearMessage();
        if (!name) {
            printMessage('Please enter your name', '#ef4444');
            return;
        }
        try {
            const res = await fetch('/api/users', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null;
            try {
                data = text ? JSON.parse(text) : null;
            } catch (_) {
            }
            if (res.status === 201 && data && data.id) {
                setUser({id: data.id, name: data.name || name});
                renderUserBar();
                await loadRooms();
                return;
            }
            if (res.status === 409) {
                printMessage('User already exists - Choose another name', '#ef4444');
            } else {
                printMessage('Login failed', '#ef4444');
                statusEl.style.color = '#ef4444';
                statusEl.textContent = (data && data.error) ? data.error : 'Login failed';
            }
        } catch (e) {
            printMessage('Network error during login', '#ef4444');
        }
    }

    function printMessage(text, color) {
        msg.style.color = color;
        msg.textContent = text;
    }

    function clearMessage() {
        msg.style.color = '';
        msg.textContent = '';
    }

    async function connectUser(name) {
        clearMessage();
        if (!name) {
            printMessage('Please enter your name', '#ef4444');
            return;
        }
        try {
            const res = await fetch('/api/users', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null;
            try {
                data = text ? JSON.parse(text) : null;
            } catch (_) {
            }
            if (res.status === 201 && data && data.id) {
                setUser({id: data.id, name: data.name || name});
                return;
            }
            if (res.status === 409) {
                printMessage('User already exists', '#ef4444');
            } else {
                printMessage('Login failed', '#ef4444');
            }
        } catch (e) {
            printMessage('Network error during login', '#ef4444');
        }
    }

    async function disconnectUser() {
        clearMessage();
        let user = getUser();
        try {
            const res = await fetch(`/api/users/${encodeURIComponent(user.id)}`, {
                method: 'DELETE',
                headers: {'Content-Type': 'application/json'}
            });
            if (res.status === 200) {
                clearUser();
            } else {
                printMessage('Logout failed', '#ef4444');
            }
        } catch (e) {
            printMessage('Network error during login', '#ef4444');
        }
    }


    function renderRooms(rooms) {
        if(!list) {return;}
        // Clear current list
        list.innerHTML = '';
        if (!Array.isArray(rooms) || rooms.length === 0) {
            printMessage('No rooms yet. Create the first one!', '');
            return;
        }

        clearMessage();

        for (const r of rooms) {
            const li = document.createElement('li');
            const div = document.createElement('div');
            const name = r && r.name ? r.name : '(unnamed)';
            const id = r && r.id ? r.id : '';

            div.className = 'flex-div';

            // Anchor to open the room page
            const a = document.createElement('a');
            a.href = id ? `/room/${encodeURIComponent(id)}` : '#';
            a.textContent = `${name}`;
            a.className = 'room-name'
            if (!id) a.style.pointerEvents = 'none';

            // Delete button
            const del = document.createElement('button');
            del.type = 'button';
            del.textContent = 'Delete';
            del.className = 'delete-room'
            del.addEventListener('click', async function (e) {
                e.preventDefault();
                e.stopPropagation();
                if (!id) return;
                const confirmMsg = `Delete room "${name}" ?`;
                const ok = window.confirm(confirmMsg);
                if (!ok) return;
                try {
                    const res = await fetch(`/api/room/${encodeURIComponent(id)}`, {method: 'DELETE'});
                    if (res.ok) {
                        // Refresh list after deletion
                        loadRooms();
                    } else {
                        const t = await res.text();
                        let d = null;
                        try {
                            d = t ? JSON.parse(t) : null;
                        } catch (_) {
                        }
                        alert(d && d.error ? d.error : `Failed to delete room (status ${res.status})`);
                    }
                } catch (_) {
                    alert('Network error while deleting room');
                }
            });

            div.appendChild(a);
            div.appendChild(del);
            li.appendChild(div);
            list.appendChild(li);
        }
    }

    async function loadRooms() {
        if(!list) {return;}
        printMessage('Loading rooms…', '');
        try {
            const res = await fetch('/api/room');
            const text = await res.text();
            let data = null;
            try {
                data = text ? JSON.parse(text) : null;
            } catch (_) {
            }
            if (res.ok) {
                renderRooms(data || []);
            } else {
                printMessage(`Failed to load rooms (status ${res.status})`, '#ef4444');
                list.innerHTML = '';
            }
        } catch (e) {
            printMessage('Network error while loading rooms', '#ef4444');
            list.innerHTML = '';
        }
    }

    async function createRoom() {
        clearMessage();

        const name = (input.value || '').trim();
        if (!name) {
            printMessage('Please enter a room name', '#ef4444');
            return;
        }
        createRoomBtn.disabled = true;
        try {
            const res = await fetch('/api/room', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify(name)
            });
            const text = await res.text();
            let data = null;
            try {
                data = text ? JSON.parse(text) : null;
            } catch (_) {
            }

            if (res.status === 201) {
                let textContent = 'Room created' + (data && data.name ? `: ${data.name}` : '');
                printMessage(textContent, '#22c55e');
                input.value = '';
                // Refresh room list
                loadRooms();
            } else if (res.status === 409) {
                printMessage('Room already exists', '#ef4444');
            } else {
                printMessage('Failed to create room', '#ef4444');
            }
        } catch (e) {
            printMessage('Network error while creating rooms', '#ef4444');
        } finally {
            createRoomBtn.disabled = false;
        }
    }

    if(createRoomBtn) {
        createRoomBtn.addEventListener('click', createRoom);
    }
    if(input) {
        input.addEventListener('keydown', function (e) {
            if (e.key === 'Enter') createRoom();
        });
    }
    // Initial auth and load
    renderUserBar();


    function getRoomIdFromPath() {
        try {
            const parts = (window.location.pathname || '').split('/').filter(Boolean);
            if (parts.length >= 2 && parts[0] === 'room') {
                return decodeURIComponent(parts[1]);
            }
        } catch (_) {
        }
        return '';
    }

    function renderCards(cards) {
        cardsGrid.innerHTML = '';
        if (!Array.isArray(cards) || cards.length === 0) {
            printMessage('No cards available.', '');
            return;
        }
        clearMessage();

        for (const c of cards) {
            const chip = document.createElement('button');
            chip.type = 'button';
            chip.className = 'card-chip';
            chip.textContent = c && c.label ? String(c.label) : '?';
            chip.setAttribute('data-id', c && c.id ? String(c.id) : '');
            const value = typeof c?.value === 'number' ? c.value : NaN;
            chip.addEventListener('click', async () => {
                await sendVote(value, chip);
            });
            cardsGrid.appendChild(chip);
        }
    }

    async function loadCards() {
        if(!cardsGrid) {return;}
        printMessage('Loading cards…', '');
        try {
            const res = await fetch('/api/cards');
            const text = await res.text();
            let data = null;
            try {
                data = text ? JSON.parse(text) : null;
            } catch (_) {
            }
            if (res.ok) {
                renderCards(data || []);
            } else {
                printMessage(`Failed to load cards (status ${res.status})`, '#ef4444');
                cardsGrid.innerHTML = '';
            }
        } catch (e) {
            printMessage('Network error while loading cards', '#ef4444');
            cardsGrid.innerHTML = '';
        }
    }

    async function sendVote(value, chipEl) {
        const user = getUser();
        if (!user || !user.id) {
            printMessage('Please login before voting.', '#ef4444');
            return;
        }

        const chips = Array.from(cardsGrid.querySelectorAll('button.card-chip'));
        chips.forEach(b => b.disabled = true);

        try {

            __pp_ws.send(JSON.stringify({voter_uuid: String(user.id), value: Number(value), visibility_toggle:false, clear_all: false}));

            chips.forEach(b => b.classList.remove('is-selected'));
            if (chipEl) chipEl.classList.add('is-selected');

        } catch (e) {
            printMessage('Network error while sending vote', '#ef4444');
        } finally {
            chips.forEach(b => b.disabled = false);
        }
    }

    function formatCardValue(v) {
        if (typeof v !== 'number' || isNaN(v)) return '?';
        if (v < 0) return '?';
        if (Math.abs(v - 0.5) < 1e-6) return '1/2';
        if (Math.abs(v - Math.round(v)) < 1e-6) return String(Math.round(v));
        return String(v);
    }

    function renderVotes(votes, visible) {
        votesList.innerHTML = '';
        if (!Array.isArray(votes) || votes.length === 0) {
            printMessage('No votes yet.', '');
            return;
        }

        clearMessage();

        for (const vt of votes) {
            const row = document.createElement('div');
            row.className = 'votes-row';

            const nameEl = document.createElement('div');
            nameEl.className = 'votes-name';
            const uid = vt && vt.voter_uuid ? String(vt.voter_uuid) : '';
            const user = vt.voter_name ? String(vt.voter_name) : null;
            nameEl.textContent = user ? user : (uid ? uid : 'Unknown');

            const cardEl = document.createElement('div');
            cardEl.className = 'card-chip';
            const label = vt.label;
            cardEl.textContent = visible ? label : '***';

            row.appendChild(nameEl);
            row.appendChild(cardEl);
            votesList.appendChild(row);
        }
    }

    async function loadVotes(votes) {
        if (votes) {

            let wsResponse = JSON.parse(votes);
            let votesToDisplay = wsResponse.votes;
            let visible = wsResponse.visible;

            renderVotes(votesToDisplay, visible);
        }
    }

    async function clearAllVotes() {
        clearMessage();

        if (!confirm('Clear all votes for this room?')) return;
        clearVotesBtn.disabled = true;
        toggleValuesBtn.disabled = true;
        try {
            __pp_ws.send(JSON.stringify({voter_uuid: "", value: Number(0), visibility_toggle:false, clear_all: true}));
        } catch (_) {
            printMessage('Network error while clearing votes', '#ef4444');
        } finally {
            clearVotesBtn.disabled = false;
            toggleValuesBtn.disabled = false;
        }
    }

    async function toggleValues() {
        clearMessage();
        clearVotesBtn.disabled = true;
        toggleValuesBtn.disabled = true;
        try {
            __pp_ws.send(JSON.stringify({voter_uuid: "", value: Number(0), visibility_toggle:true, clear_all: false}));
        } catch (_) {
            printMessage('Network error while toggling display', '#ef4444');
        } finally {
            clearVotesBtn.disabled = false;
            toggleValuesBtn.disabled = false;
        }
    }

    // Wire buttons
    if (clearVotesBtn) {
        clearVotesBtn.addEventListener('click', clearAllVotes);
    }
    if (toggleValuesBtn) {
        toggleValuesBtn.addEventListener('click', toggleValues);
    }

    renderUserBar();
    // Shared WebSocket connection with simple reconnect/backoff
    let __pp_ws = null;
    let __pp_ws_retry = 0;
    function setWsStatus(text, color=''){
        if (!wsStatusEl) return;
        wsStatusEl.textContent = text;
        wsStatusEl.style.color = color || '';
    }
    function setupWs() {
        const roomId = getRoomIdFromPath();
        if (!roomId) return;
        const protocol = (location.protocol === 'https:') ? 'wss' : 'ws';
        const url = `${protocol}://${location.host}/ws/room/${encodeURIComponent(roomId)}`;

        if (__pp_ws && (__pp_ws.readyState === WebSocket.OPEN || __pp_ws.readyState === WebSocket.CONNECTING)) {
            return;
        }
        if (__pp_ws) {
            try { __pp_ws.close(); } catch (_) {}
        }

        function connect() {
            console.log('[WS] connecting to', url, 'at', new Date().toISOString());
            setWsStatus('WS: connecting…');
            __pp_ws = new WebSocket(url);
            __pp_ws.onopen = () => {
                __pp_ws_retry = 0;
                console.log('[WS] open', new Date().toISOString());
                setWsStatus('WS: connected', '#22c55e');
            };
            __pp_ws.onmessage = async (ev) => {
                try { console.log('[WS] message', ev.data); } catch (_) {}
                await loadVotes(ev.data);
            };
            __pp_ws.onclose = (ev) => {
                const delay = Math.min(1000 * Math.pow(2, __pp_ws_retry++), 10000);
                console.warn('[WS] close', { code: ev.code, reason: ev.reason, wasClean: ev.wasClean, retryInMs: delay });
                setWsStatus(`WS: closed — retrying in ${delay}ms`, '#f59e0b');
                setTimeout(connect, delay);
            };
            __pp_ws.onerror = (err) => {
                console.error('[WS] error', err);
                setWsStatus('WS: error — reconnecting…', '#ef4444');
                try { __pp_ws.close(); } catch (_) {}
            };
        }
        connect();
    }

    // "Main" method to load all elements and show login messages
    await checkLogin();
    if (getUser()) {
        await Promise.all([loadRooms(), loadCards(), loadVotes()]);
        setupWs();
    } else {
        if (msg) {
            printMessage('Please Login', '');
        }
        setWsStatus('WS: waiting for login');
    }
})();
