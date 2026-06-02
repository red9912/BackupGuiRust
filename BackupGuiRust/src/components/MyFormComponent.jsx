import React, { useState, useEffect } from 'react';
import { Form, Button } from 'react-bootstrap';
import { confirm } from '@tauri-apps/api/dialog'; // Importa il metodo confirm

const MyFormComponent = ({ updatePreferencesForPath, setPreferences, preferences, saveSettings, language, handleReset, selectedPreferences, preferences_btns, updatePreferencesBtns }) => {
    const [isdesired_extEnabled, setIsdesired_extEnabled] = useState(false);
    const [isunwanted_extEnabled, setIsunwanted_extEnabled] = useState(false);
    const [isunwanted_pathsEnabled, setIsunwanted_pathsEnabled] = useState(false);
    const [switches, setSwitches] = useState({
        all: false,
        documents: false,
        code: false,
        archive: false,
        image: false,
        audio: false,
        video: false,
        other: false,
        desired_ext: "",
        unwanted_ext: "",
        unwanted_paths: "",
    });
    const [cambiamenti, setCambiamenti] = useState(false);
    const [isDisabled, setIsDisabled] = useState(false);
    const [areOtherSwitchesDisabled, setAreOtherSwitchesDisabled] = useState(false);

    useEffect(() => {
        if (selectedPreferences && Object.keys(selectedPreferences).length > 0) {
            setSwitches(selectedPreferences);
            setIsdesired_extEnabled(selectedPreferences.desired_ext !== "" ? true : false);
            setIsunwanted_extEnabled(selectedPreferences.unwanted_ext !== "" ? true : false);
            setIsunwanted_pathsEnabled(selectedPreferences.unwanted_paths !== "" ? true : false);

            // Verifica se il percorso è un file
            const path = selectedPreferences.path;
            const isFile = path.includes('.') && !path.endsWith('.');
            setIsDisabled(isFile);

            // Disabilitare tutti gli altri switch se "all" è selezionato
            setAreOtherSwitchesDisabled(selectedPreferences.all);

            // Non attivare automaticamente desired_ext
            if (selectedPreferences.all) {
                setIsdesired_extEnabled(false);
            }
        } else {
            resetSwitches();
            setIsDisabled(true);  // Disabilita tutti gli switch se selectedPreferences è vuoto
        }
    }, [selectedPreferences]);

    useEffect(() => {
        if (cambiamenti) {
            updatePreferencesForPath(selectedPreferences?.path, switches);
            setCambiamenti(false);
        }
    }, [cambiamenti, switches, selectedPreferences, updatePreferencesForPath]);

    const resetSwitches = () => {
        setSwitches({
            all: false,
            documents: false,
            code: false,
            archive: false,
            image: false,
            audio: false,
            video: false,
            other: false,
            desired_ext: "",
            unwanted_ext: "",
            unwanted_paths: "",
        });
        setIsdesired_extEnabled(false);
        setIsunwanted_extEnabled(false);
        setIsunwanted_pathsEnabled(false);
        setAreOtherSwitchesDisabled(false);
    };

    const handleSwitchChange = (e) => {
        const { id, checked } = e.target;
        if (id === "all") {
            setSwitches((prev_switches) => ({
                ...prev_switches,
                all: checked,
                documents: false,
                code: false,
                archive: false,
                image: false,
                audio: false,
                video: false,
                other: false,
                desired_ext: ""
            }));
            setAreOtherSwitchesDisabled(checked);
            setIsdesired_extEnabled(false); // Disattiva desired_ext quando all è abilitato
        } else {
            setSwitches((prevSwitches) => ({
                ...prevSwitches,
                [id]: checked,
            }));
        }
        setCambiamenti(true);
    };

    const handleSwitchChangedesired_ext = (e) => {
        const { checked } = e.target;
        setIsdesired_extEnabled(checked);
        if (checked) {
            if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])
                setSwitches((prevSwitches) => ({
                    ...prevSwitches,
                    desired_ext: preferences_btns()[selectedPreferences.path][0],
                }));
        } else {
            setSwitches((prevSwitches) => ({
                ...prevSwitches,
                desired_ext: "",
            }));
        }
        setCambiamenti(true);
    };

    const handleSwitchChangeunwanted_ext = (e) => {
        const { checked } = e.target;
        setIsunwanted_extEnabled(checked);
        if (checked) {
            if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])
                setSwitches((prevSwitches) => ({
                    ...prevSwitches,
                    unwanted_ext: preferences_btns()[selectedPreferences.path][1],
                }));
        } else {
            setSwitches((prevSwitches) => ({
                ...prevSwitches,
                unwanted_ext: "",
            }));
        }
        setCambiamenti(true);
    };

    const handleSwitchChangeunwanted_paths = (e) => {
        const { checked } = e.target;
        setIsunwanted_pathsEnabled(checked);
        if (checked) {
            if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])
                setSwitches((prevSwitches) => ({
                    ...prevSwitches,
                    unwanted_paths: preferences_btns()[selectedPreferences.path][2],
                }));
        } else {
            setSwitches((prevSwitches) => ({
                ...prevSwitches,
                unwanted_paths: "",
            }));
        }
        setCambiamenti(true);
    };

    const handledesired_extChange = (e) => {
        const { value } = e.target;
        setSwitches((prevSwitches) => ({
            ...prevSwitches,
            desired_ext: value,
        }));
        if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path]){
            let stuff = preferences_btns()[selectedPreferences.path];
            stuff[0] = value;
            updatePreferencesBtns(selectedPreferences.path, stuff);
        }
        setCambiamenti(true);
    };

    const handleunwanted_extChange = (e) => {
        const { value } = e.target;
        setSwitches((prevSwitches) => ({
            ...prevSwitches,
            unwanted_ext: value,
        }));
        if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path]){
            let stuff = preferences_btns()[selectedPreferences.path];
            stuff[1] = value;
            updatePreferencesBtns(selectedPreferences.path, stuff);
        }
        setCambiamenti(true);
    };

    const handleunwanted_pathsChange = (e) => {
        const { value } = e.target;
        setSwitches((prevSwitches) => ({
            ...prevSwitches,
            unwanted_paths: value,
        }));
        if (preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path]){
            let stuff = preferences_btns()[selectedPreferences.path];
            stuff[2] = value;
            updatePreferencesBtns(selectedPreferences.path, stuff);
        }
        setCambiamenti(true);
    };

    const confirmReset = async () => {
        try {
            const confirmed = await confirm(`${texts[language].confirmReset}`, {
                title: 'Conferma Reset',
                type: 'warning',
            });

            if (confirmed) {
                await handleReset(); // Chiama la funzione di reset se confermato
                resetSwitches();
                console.log('Reset eseguito con successo');
            }
        } catch (error) {
            console.error('Errore durante la conferma del reset:', error);
        }
    };

    const confirmSettings = () => {
        saveSettings();
    };

    const texts = {
        EN: {
            all: "All",
            documents: "Documents",
            images: "Images",
            audio: "Audio",
            video: "Video",
            archive: "Archive",
            code: "Code",
            other: "Other",
            desired_extensions: "Desired extensions",
            unwanted_extensions: "Unwanted extensions",
            unwanted_path: "Unwanted paths",
            reset: "Reset",
            confirmReset: "Are you sure you want to reset the page?",
            save: "Save",
            placeholderExtensions: "png, jpg, ...",
            placeholderPaths: "\\images, \\documents"
        },
        IT: {
            all: "Tutti",
            documents: "Documenti",
            images: "Immagini",
            audio: "Audio",
            video: "Video",
            archive: "Archivio",
            code: "Codice",
            other: "Altro",
            desired_extensions: "Estensioni desiderate",
            unwanted_extensions: "Estensioni indesiderate",
            unwanted_path: "Percorsi indesiderati",
            reset: "Ripristina",
            confirmReset: "Sei sicuro di voler resettare la pagina?",
            save: "Salva",
            placeholderExtensions: "png, jpg, ...",
            placeholderPaths: "\\immagini, \\documenti"
        }
    };

    return (
        <Form>
            <div className='form-grid custom-form-grid'>
                <Form.Check type="switch" id="all" label={texts[language].all} className="custom-form-check" checked={switches.all} onChange={handleSwitchChange} disabled={isDisabled} />
                <Form.Check type="switch" id="documents" label={texts[language].documents} className="custom-form-check" checked={switches.documents} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check type="switch" id="image" label={texts[language].images} className="custom-form-check" checked={switches.image} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check type="switch" id="audio" label={texts[language].audio} className="custom-form-check" checked={switches.audio} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check type="switch" id="video" label={texts[language].video} className="custom-form-check" checked={switches.video} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check type="switch" id="archive" label={texts[language].archive} className="custom-form-check" checked={switches.archive} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check type="switch" id="code" label={texts[language].code} className="custom-form-check" checked={switches.code} onChange={handleSwitchChange} disabled={isDisabled || areOtherSwitchesDisabled} />
                <Form.Check
                    type="switch"
                    id="other"
                    label={texts[language].other}
                    className="custom-form-check"
                    checked={switches.other}
                    onChange={handleSwitchChange}
                    disabled={isDisabled || areOtherSwitchesDisabled}
                />
            </div>
            <div className="spacer"></div>
            <div className="other-section">

                <Form.Group
                    className={`mb-3 ${!isdesired_extEnabled && !switches.all ? 'disabled-form-group' : ''} ${switches.all ? 'custom-form-group all-active' : ''}`}
                    controlId="formGroupOtherdesired_extensions"
                >                    <div className="d-flex align-items-center">
                        <Form.Check
                            type="switch"
                            id="desired_ext"
                            className="custom-form-check"
                            checked={isdesired_extEnabled}
                            onChange={handleSwitchChangedesired_ext}
                            disabled={isDisabled || switches.all}
                        />
                        <Form.Label className="custom-label custom-de">{texts[language].desired_extensions}</Form.Label>
                    </div>
                    <Form.Control
                        type="text"
                        placeholder={texts[language].placeholderExtensions}
                        disabled={!isdesired_extEnabled || isDisabled || switches.all}
                        className={`textbox ${(!isdesired_extEnabled || isDisabled || switches.all) ? 'disabled-textbox' : ''} flex-grow-1`}
                        value={(preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])? preferences_btns()[selectedPreferences.path][0] : ""}
                        onChange={handledesired_extChange}
                    />
                </Form.Group>

                <Form.Group className={`mb-3 ${!isunwanted_extEnabled ? 'disabled-form-group' : ''}`} controlId="formGroupunwanted_extensions">
                    <div className="d-flex align-items-center">
                        <Form.Check
                            type="switch"
                            id="unwanted_ext"
                            className="custom-form-check"
                            checked={isunwanted_extEnabled}
                            onChange={handleSwitchChangeunwanted_ext}
                            disabled={isDisabled}
                        />
                        <Form.Label className="custom-label">{texts[language].unwanted_extensions}</Form.Label>
                    </div>
                    <Form.Control
                        type="text"
                        placeholder={texts[language].placeholderExtensions}
                        disabled={!isunwanted_extEnabled || isDisabled}
                        className={`textbox ${(!isunwanted_extEnabled || isDisabled) ? 'disabled-textbox' : ''}`}
                        value={(preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])? preferences_btns()[selectedPreferences.path][1] : ""}
                        onChange={handleunwanted_extChange}
                    />
                </Form.Group>

                <Form.Group className={`mb-3 ${!isunwanted_pathsEnabled ? 'disabled-form-group' : ''}`} controlId="formGroupunwanted_paths">
                    <div className="d-flex align-items-center">
                        <Form.Check
                            type="switch"
                            id="unwanted_paths"
                            className="custom-form-check"
                            checked={isunwanted_pathsEnabled}
                            onChange={handleSwitchChangeunwanted_paths}
                            disabled={isDisabled}
                        />
                        <Form.Label className="custom-label">{texts[language].unwanted_path}</Form.Label>
                    </div>
                    <Form.Control
                        type="text"
                        placeholder={texts[language].placeholderPaths}
                        disabled={!isunwanted_pathsEnabled || isDisabled}
                        className={`textbox ${(!isunwanted_pathsEnabled || isDisabled) ? 'disabled-textbox' : ''}`}
                        value={(preferences_btns() && selectedPreferences && selectedPreferences.path && preferences_btns()[selectedPreferences.path])? preferences_btns()[selectedPreferences.path][2] : ""}
                        onChange={handleunwanted_pathsChange}
                    />
                </Form.Group>
            </div>
            <div className='saveResetButtons'>
                <Button variant="outline-danger" className='reset' onClick={confirmReset}>{texts[language].reset}</Button>{' '}
                <Button variant="outline-success" className='save' onClick={confirmSettings}>{texts[language].save}</Button>{' '}
            </div>
        </Form>
    );
};

export default MyFormComponent;

